//! `Provider` trait and a closure-based implementation (AGENTS.md §5).
//!
//! [`Provider<T>`] is the minimal DI strategy interface: something that can
//! produce a `T` (returning [`CoreError`] on failure). [`ClosureProvider`]
//! wraps any `Fn() -> Result<T, CoreError>` so callers can register simple
//! factories without writing a dedicated struct.
use crate::error::CoreError;
use std::marker::PhantomData;
/// Strategy interface that produces a value of type `T` on demand.
///
/// Implementations must be `Send+Sync` so providers can live behind `Arc` or
/// `Box<dyn Provider<T>>` in the shared `ServiceContainer`.
pub trait Provider<T>: Send+Sync{
    /// Produce a value of type `T`.
    fn provide(&self) -> Result<T, CoreError>;
}
/// [`Provider`] backed by an arbitrary `Fn() -> Result<T, CoreError>` closure.
pub struct ClosureProvider<T, F>
where
    F: Fn() -> Result<T, CoreError>+Send+Sync,
    T: Send+Sync,
{
    closure: F,
    _marker: PhantomData<T>,
}
impl<T, F> ClosureProvider<T, F>
where
    F: Fn() -> Result<T, CoreError>+Send+Sync,
    T: Send+Sync,
{
    /// Wrap `closure` so it can be used as a [`Provider<T>`].
    pub fn new(closure: F) -> Self{
        ClosureProvider{ closure, _marker: PhantomData }
    }
}
impl<T, F> Provider<T> for ClosureProvider<T, F>
where
    F: Fn() -> Result<T, CoreError>+Send+Sync,
    T: Send+Sync,
{
    fn provide(&self) -> Result<T, CoreError>{
        (self.closure)()
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn closure_provider_returns_ok_value(){
        let provider=ClosureProvider::new(|| Ok(42i32));
        let value=provider.provide().expect("provide ok");
        assert_eq!(value, 42);
    }
    #[test]
    fn closure_provider_propagates_error(){
        let provider: ClosureProvider<i32, _>=ClosureProvider::new(|| Err(CoreError::Config("fail".to_string())));
        let result=provider.provide();
        assert!(result.is_err());
        match result{
            Err(CoreError::Config(msg))=>{
                assert_eq!(msg, "fail");
            }
            _=>{
                panic!("expected Config error");
            }
        }
    }
    #[test]
    fn closure_provider_satisfies_provider_trait_object(){
        let provider: Box<dyn Provider<i32>>=Box::new(ClosureProvider::new(|| Ok(7)));
        assert_eq!(provider.provide().expect("provide ok"), 7);
    }
}
