import {useMutation, useQuery, useQueryClient} from '@tanstack/react-query';
import {createProfile, deleteProfile, listProfiles, updateProfile} from '../api/endpoints/profiles';
import type {Profile} from '../api/types';
export interface CreateProfileInput{
    name: string;
    nativeLang: string;
    targetLang: string;
}
export interface UpdateProfileInput{
    id: number;
    name: string;
}
export function useProfiles(){
    const queryClient=useQueryClient();
    const {data: profiles, isLoading, error}=useQuery({
        queryKey: ['profiles'],
        queryFn: () => listProfiles(),
    });
    const createMutation=useMutation({
        mutationFn: (input: CreateProfileInput) => createProfile(input.name, input.nativeLang, input.targetLang),
        onSuccess: () => queryClient.invalidateQueries({queryKey: ['profiles']}),
    });
    const updateMutation=useMutation({
        mutationFn: (input: UpdateProfileInput) => updateProfile(input.id, input.name),
        onSuccess: () => queryClient.invalidateQueries({queryKey: ['profiles']}),
    });
    const deleteMutation=useMutation({
        mutationFn: (id: number) => deleteProfile(id),
        onSuccess: () => queryClient.invalidateQueries({queryKey: ['profiles']}),
    });
    return{
        profiles: (profiles ?? []) as Profile[],
        createProfile: createMutation.mutateAsync,
        updateProfile: updateMutation.mutateAsync,
        deleteProfile: deleteMutation.mutateAsync,
        isLoading,
        error,
    };
}
