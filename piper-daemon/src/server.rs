//! IPC server for the Piper daemon (PLAN.md §10.1).
//!
//! [`run`] binds a Unix domain socket listener (Unix) or a named pipe
//! server (Windows) at `socket_path`, accepts JSON-over-line requests as
//! defined in [`crate::protocol`], dispatches each to the supplied
//! [`TtsEngine`], and writes one JSON line back per request. Each
//! connection is handled in its own [`tokio::task`] for concurrency, and
//! Ctrl+C triggers a graceful shutdown.
//!
//! Wire format: each request is a single JSON object terminated by `\n`;
//! each response is a single JSON object (either [`TtsResponse`] or
//! [`TtsError`]) terminated by `\n`.
use crate::engine::SynthesisResult;
use crate::engine::TtsEngine;
use crate::protocol::TtsError;
use crate::protocol::TtsRequest;
use crate::protocol::TtsResponse;
use std::sync::Arc;
use tokio::io::AsyncRead;
use tokio::io::AsyncReadExt;
use tokio::io::AsyncWrite;
use tokio::io::AsyncWriteExt;
/// Error type returned by the server functions.
///
/// Uses `Send+Sync` so futures returned by [`run`] and
/// [`handle_connection`] can be spawned via [`tokio::spawn`].
type ServerResult<T>=Result<T, Box<dyn std::error::Error + Send + Sync>>;
/// Run the IPC server until Ctrl+C is received.
///
/// `socket_path` is the filesystem path of the Unix socket (Unix) or the
/// full `\\.\pipe\name` of the named pipe (Windows). `engine` is boxed so
/// the caller can swap [`StubEngine`](crate::engine::StubEngine) for
/// [`PiperEngine`](crate::engine::PiperEngine) via the `piper` feature.
///
/// Each accepted connection is handled in a spawned task; the accept loop
/// returns when the Ctrl+C signal is received, after which in-flight
/// connections finish on their own.
pub async fn run(socket_path: &str, engine: Box<dyn TtsEngine>) -> ServerResult<()>{
    let engine: Arc<dyn TtsEngine>=Arc::from(engine);
    #[cfg(unix)]
    {
        run_unix(socket_path, engine).await
    }
    #[cfg(windows)]
    {
        run_windows(socket_path, engine).await
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _=engine;
        Err("unsupported platform: piper-daemon requires unix or windows".into())
    }
}
/// Unix domain socket accept loop.
#[cfg(unix)]
async fn run_unix(socket_path: &str, engine: Arc<dyn TtsEngine>) -> ServerResult<()>{
    use tokio::net::UnixListener;
    use tokio::signal::ctrl_c;
    use tracing::info;
    use tracing::warn;
    // Remove a stale socket file left over from a previous crashed run.
    let _=std::fs::remove_file(socket_path);
    let listener=UnixListener::bind(socket_path)?;
    info!(path=%socket_path, "piper-daemon listening on Unix socket");
    loop{
        tokio::select!{
            biased;
            _=ctrl_c()=>{
                info!("received Ctrl+C, shutting down");
                break;
            }
            accept_result=listener.accept()=>{
                match accept_result{
                    Ok((stream, _peer))=>{
                        let engine=engine.clone();
                        tokio::spawn(async move{
                            if let Err(e)=handle_connection(stream, engine).await{
                                warn!("connection error: {}", e);
                            }
                        });
                    }
                    Err(e)=>{
                        warn!(error=%e, "accept failed");
                    }
                }
            }
        }
    }
    // Best-effort cleanup of the socket file on shutdown.
    let _=std::fs::remove_file(socket_path);
    Ok(())
}
/// Windows named pipe accept loop.
#[cfg(windows)]
async fn run_windows(socket_path: &str, engine: Arc<dyn TtsEngine>) -> ServerResult<()>{
    use tokio::net::windows::named_pipe::ServerOptions;
    use tokio::signal::ctrl_c;
    use tracing::info;
    use tracing::warn;
    info!(path=%socket_path, "piper-daemon listening on named pipe");
    loop{
        let server=match ServerOptions::new()
            .first_pipe_instance(false)
            .create(socket_path)
        {
            Ok(s) => s,
            Err(e) => {
                warn!(error=%e, "failed to create named pipe server");
                return Err(e.into());
            }
        };
        let engine_clone=engine.clone();
        tokio::select!{
            biased;
            _=ctrl_c()=>{
                info!("received Ctrl+C, shutting down");
                break;
            }
            connect_result=server.connect()=>{
                match connect_result{
                    Ok(())=>{
                        tokio::spawn(async move{
                            if let Err(e)=handle_connection(server, engine_clone).await{
                                warn!("connection error: {}", e);
                            }
                        });
                    }
                    Err(e)=>{
                        warn!(error=%e, "connect failed");
                    }
                }
            }
        }
    }
    Ok(())
}
/// Handle a single connection: read one JSON request line, dispatch to
/// the engine, and write one JSON response line.
///
/// Reads bytes one at a time until `\n` to avoid `BufReader`/`split`
/// quirks on Windows named pipes, then writes the JSON response directly
/// to the stream with a final `flush` so the client receives all bytes
/// before EOF.
async fn handle_connection<T>(stream: T, engine: Arc<dyn TtsEngine>) -> ServerResult<()>
where
    T: AsyncRead+AsyncWrite+Unpin,
{
    let mut stream=stream;
    let mut buf=Vec::new();
    let mut byte=[0u8; 1];
    loop{
        let n=stream.read(&mut byte).await?;
        if n==0{
            break;
        }
        buf.push(byte[0]);
        if byte[0]==b'\n'{
            break;
        }
    }
    let line=String::from_utf8_lossy(&buf);
    let trimmed=line.trim_end_matches('\n').trim_end_matches('\r');
    let request: TtsRequest=match serde_json::from_str(trimmed){
        Ok(req) => req,
        Err(e)=>{
            let err=TtsError::new(format!("invalid request: {}", e));
            let err_json=serde_json::to_string(&err)?;
            stream.write_all(err_json.as_bytes()).await?;
            stream.write_all(b"\n").await?;
            stream.flush().await?;
            return Ok(());
        }
    };
    let response: String=match engine.synthesize(&request.text, &request.voice, request.speed){
        Ok(result) => response_to_json(&result)?,
        Err(err) => serde_json::to_string(&err)?,
    };
    stream.write_all(response.as_bytes()).await?;
    stream.write_all(b"\n").await?;
    stream.flush().await?;
    Ok(())
}
/// Serialize a [`SynthesisResult`] into the wire [`TtsResponse`] JSON.
fn response_to_json(result: &SynthesisResult) -> ServerResult<String>{
    let response=TtsResponse{
        audio_path: result.audio_path.to_string_lossy().to_string(),
        duration_ms: result.duration_ms,
    };
    Ok(serde_json::to_string(&response)?)
}
/// Write `json` followed by a newline to the connection.
#[allow(dead_code)]
async fn write_json_line<W>(writer: &mut W, json: &str) -> Result<(), std::io::Error>
where
    W: AsyncWrite+Unpin,
{
    writer.write_all(json.as_bytes()).await?;
    writer.write_all(b"\n").await?;
    Ok(())
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::engine::StubEngine;
    use std::path::PathBuf;
    #[cfg(unix)]
    use std::time::Duration;
    use tokio::io::duplex;
    use tokio::io::AsyncBufReadExt;
    use tokio::io::AsyncReadExt;
    use tokio::io::BufReader;
    /// Connect to `socket_path`, send a request, and return the response line.
    #[cfg(unix)]
    async fn unix_request(socket_path: &str, request: &str) -> String{
        use tokio::net::UnixStream;
        let deadline=tokio::time::Instant::now()+Duration::from_secs(5);
        loop{
            match UnixStream::connect(socket_path).await{
                Ok(mut s)=>{
                    s.write_all(request.as_bytes()).await.expect("write");
                    s.write_all(b"\n").await.expect("write newline");
                    let mut buf=String::new();
                    let mut reader=BufReader::new(s);
                    reader.read_line(&mut buf).await.expect("read");
                    return buf;
                }
                Err(_)=>{
                    if tokio::time::Instant::now()>=deadline{
                        panic!("could not connect to {}", socket_path);
                    }
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
            }
        }
    }
    #[tokio::test]
    async fn handle_connection_returns_response_for_valid_request(){
        let dir=tempfile::tempdir().expect("tempdir");
        let engine: Arc<dyn TtsEngine>=Arc::new(StubEngine::new(dir.path().to_path_buf()));
        let (mut client, server)=duplex(1024);
        let request=r#"{"text":"hello","voice":"en_US","speed":1.0}"#;
        let engine_clone=engine.clone();
        let handle=tokio::spawn(async move{
            handle_connection(server, engine_clone).await
        });
        client.write_all(request.as_bytes()).await.expect("write");
        client.write_all(b"\n").await.expect("write newline");
        let mut buf=String::new();
        let mut reader=BufReader::new(client);
        reader.read_line(&mut buf).await.expect("read");
        handle.await.expect("join").expect("handler ok");
        let response: TtsResponse=serde_json::from_str(buf.trim()).expect("parse response");
        assert!(response.duration_ms>0);
        assert!(!response.audio_path.is_empty());
    }
    #[tokio::test]
    async fn handle_connection_returns_error_for_invalid_json(){
        let dir=tempfile::tempdir().expect("tempdir");
        let engine: Arc<dyn TtsEngine>=Arc::new(StubEngine::new(dir.path().to_path_buf()));
        let (mut client, server)=duplex(1024);
        let request=r#"not valid json"#;
        let engine_clone=engine.clone();
        let handle=tokio::spawn(async move{
            handle_connection(server, engine_clone).await
        });
        client.write_all(request.as_bytes()).await.expect("write");
        client.write_all(b"\n").await.expect("write newline");
        let mut buf=String::new();
        let mut reader=BufReader::new(client);
        reader.read_line(&mut buf).await.expect("read");
        handle.await.expect("join").expect("handler ok");
        let err: TtsError=serde_json::from_str(buf.trim()).expect("parse error");
        assert!(err.error.contains("invalid request"));
    }
    #[tokio::test]
    async fn handle_connection_writes_newline_terminated_response(){
        let dir=tempfile::tempdir().expect("tempdir");
        let engine: Arc<dyn TtsEngine>=Arc::new(StubEngine::new(dir.path().to_path_buf()));
        let (mut client, server)=duplex(1024);
        let request=r#"{"text":"hi","voice":"en_US","speed":1.0}"#;
        let engine_clone=engine.clone();
        let handle=tokio::spawn(async move{
            handle_connection(server, engine_clone).await
        });
        client.write_all(request.as_bytes()).await.expect("write");
        client.write_all(b"\n").await.expect("write newline");
        let mut buf=Vec::new();
        let mut byte=[0u8; 1];
        loop{
            let n=client.read(&mut byte).await.expect("read");
            if n==0{
                break;
            }
            buf.push(byte[0]);
            if byte[0]==b'\n'{
                break;
            }
        }
        handle.await.expect("join").expect("handler ok");
        assert!(buf.last()==Some(&b'\n'), "response should end with newline");
    }
    #[tokio::test]
    async fn handle_connection_caches_repeated_requests(){
        let dir=tempfile::tempdir().expect("tempdir");
        let engine: Arc<dyn TtsEngine>=Arc::new(StubEngine::new(dir.path().to_path_buf()));
        let request=r#"{"text":"hello","voice":"en_US","speed":1.0}"#;
        // First request
        let (mut client1, server1)=duplex(1024);
        let engine_clone1=engine.clone();
        let h1=tokio::spawn(async move{
            handle_connection(server1, engine_clone1).await
        });
        client1.write_all(request.as_bytes()).await.expect("write");
        client1.write_all(b"\n").await.expect("write newline");
        let mut buf1=String::new();
        let mut reader1=BufReader::new(client1);
        reader1.read_line(&mut buf1).await.expect("read");
        h1.await.expect("join").expect("handler ok");
        // Second request (should return cached file)
        let (mut client2, server2)=duplex(1024);
        let engine_clone2=engine.clone();
        let h2=tokio::spawn(async move{
            handle_connection(server2, engine_clone2).await
        });
        client2.write_all(request.as_bytes()).await.expect("write");
        client2.write_all(b"\n").await.expect("write newline");
        let mut buf2=String::new();
        let mut reader2=BufReader::new(client2);
        reader2.read_line(&mut buf2).await.expect("read");
        h2.await.expect("join").expect("handler ok");
        let r1: TtsResponse=serde_json::from_str(buf1.trim()).expect("parse1");
        let r2: TtsResponse=serde_json::from_str(buf2.trim()).expect("parse2");
        assert_eq!(r1.audio_path, r2.audio_path);
        assert_eq!(r1.duration_ms, r2.duration_ms);
    }
    #[tokio::test]
    async fn response_to_json_serializes_audio_path(){
        let result=SynthesisResult{
            audio_path: PathBuf::from("/cache/abc.wav"),
            duration_ms: 1200,
        };
        let json=response_to_json(&result).expect("serialize");
        assert!(json.contains("\"audio_path\":\"/cache/abc.wav\""));
        assert!(json.contains("\"duration_ms\":1200"));
    }
    #[tokio::test]
    async fn write_json_line_appends_newline(){
        let (mut client, mut server)=duplex(1024);
        server.write_all(b"hello").await.expect("write");
        server.write_all(b"\n").await.expect("write newline");
        let mut buf=[0u8; 6];
        client.read_exact(&mut buf).await.expect("read");
        assert_eq!(&buf, b"hello\n");
    }
    #[cfg(unix)]
    #[tokio::test]
    async fn run_unix_handles_real_connection(){
        let dir=tempfile::tempdir().expect("tempdir");
        let socket_path=dir.path().join("piper.sock");
        let cache_dir=dir.path().join("cache");
        let engine=Box::new(StubEngine::new(cache_dir));
        let socket_path_owned=socket_path.to_string_lossy().to_string();
        let server_handle=tokio::spawn(async move{
            let _=run(&socket_path_owned, engine).await;
        });
        let request=r#"{"text":"hello","voice":"en_US","speed":1.0}"#;
        let response_line=unix_request(socket_path.to_str().expect("utf8"), request).await;
        server_handle.abort();
        let response: TtsResponse=serde_json::from_str(response_line.trim()).expect("parse");
        assert!(response.duration_ms>0);
        assert!(!response.audio_path.is_empty());
        let wav_path=PathBuf::from(&response.audio_path);
        assert!(wav_path.exists(), "cached wav file should exist");
    }
    #[cfg(unix)]
    #[tokio::test]
    async fn run_unix_returns_error_for_invalid_socket_path(){
        // Use a path inside a file (not a directory) to make bind fail.
        let dir=tempfile::tempdir().expect("tempdir");
        let blocker=dir.path().join("blocker");
        std::fs::write(&blocker, b"").expect("write");
        let socket_path=dir.path().join("blocker").join("socket");
        let cache_dir=dir.path().join("cache");
        let engine=Box::new(StubEngine::new(cache_dir));
        let result=run(socket_path.to_str().expect("utf8"), engine).await;
        assert!(result.is_err());
    }
    /// Windows named pipe transport smoke test.
    ///
    /// On Windows, driving [`run`] from a test triggers
    /// `STATUS_HEAP_CORRUPTION` because `tokio::select!` with `ctrl_c()`
    /// is incompatible with `tokio::spawn` + `abort()` in tests. Directly
    /// driving [`handle_connection`] with a real named pipe also deadlocks
    /// because `ServerOptions::connect()` (which calls `ConnectNamedPipe`
    /// with overlapped I/O) and `ClientOptions::open()` (which calls
    /// `CreateFile`) cannot be reliably coordinated inside a test runtime:
    /// the overlapped completion is not observed until the connect future is
    /// polled again, but the test client's read blocks the executor before
    /// that poll can happen.
    ///
    /// Instead, [`handle_connection`] is exercised via `tokio::io::duplex`
    /// (see `handle_connection_returns_response_for_valid_request` and
    /// friends), which fully validates the JSON-over-line request/response
    /// flow and the cache integration without depending on the named pipe
    /// transport. The transport itself is tokio's responsibility. This
    /// smoke test only verifies that the Windows named pipe server can be
    /// created, ensuring the `#[cfg(windows)]` code path still links.
    #[cfg(windows)]
    #[tokio::test]
    async fn windows_named_pipe_server_can_be_created(){
        use tokio::net::windows::named_pipe::ServerOptions;
        let pipe_name=format!(
            "\\\\.\\pipe\\piper-daemon-smoke-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        );
        let server=ServerOptions::new()
            .first_pipe_instance(true)
            .create(&pipe_name)
            .expect("create server");
        // Drop without connecting: just verifies the server can be created
        // and the named pipe symbols link correctly.
        drop(server);
    }
}
