import {useMutation, useQuery, useQueryClient} from '@tanstack/react-query';
import {disablePlugin, enablePlugin, listPlugins, reloadPlugin} from '../api/endpoints/plugins';
import type {PluginInfo} from '../api/types';
export function usePlugins(){
    const queryClient=useQueryClient();
    const {data: plugins, isLoading, error}=useQuery({
        queryKey: ['plugins'],
        queryFn: () => listPlugins(),
    });
    const enableMutation=useMutation({
        mutationFn: (id: string) => enablePlugin(id),
        onSuccess: () => queryClient.invalidateQueries({queryKey: ['plugins']}),
    });
    const disableMutation=useMutation({
        mutationFn: (id: string) => disablePlugin(id),
        onSuccess: () => queryClient.invalidateQueries({queryKey: ['plugins']}),
    });
    const reloadMutation=useMutation({
        mutationFn: (id: string) => reloadPlugin(id),
        onSuccess: () => queryClient.invalidateQueries({queryKey: ['plugins']}),
    });
    return{
        plugins: (plugins ?? []) as PluginInfo[],
        enablePlugin: enableMutation.mutateAsync,
        disablePlugin: disableMutation.mutateAsync,
        reloadPlugin: reloadMutation.mutateAsync,
        isLoading,
        error,
    };
}
