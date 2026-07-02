import {useMutation, useQuery, useQueryClient} from '@tanstack/react-query';
import {createDeck, deleteDeck, listDecks, updateDeck} from '../api/endpoints/decks';
import type {Deck} from '../api/types';
export interface CreateDeckInput{
    name: string;
    sourceLang: string;
    targetLang: string;
}
export interface UpdateDeckInput{
    id: number;
    name: string;
}
export function useDecks(profileId: number|null){
    const queryClient=useQueryClient();
    const {data: decks, isLoading, error}=useQuery({
        queryKey: ['decks', profileId],
        queryFn: () => listDecks(profileId as number),
        enabled: profileId!==null,
    });
    const createMutation=useMutation({
        mutationFn: (input: CreateDeckInput) => createDeck(profileId as number, input.name, input.sourceLang, input.targetLang),
        onSuccess: () => queryClient.invalidateQueries({queryKey: ['decks', profileId]}),
    });
    const updateMutation=useMutation({
        mutationFn: (input: UpdateDeckInput) => updateDeck(input.id, input.name),
        onSuccess: () => queryClient.invalidateQueries({queryKey: ['decks', profileId]}),
    });
    const deleteMutation=useMutation({
        mutationFn: (id: number) => deleteDeck(id),
        onSuccess: () => queryClient.invalidateQueries({queryKey: ['decks', profileId]}),
    });
    return{
        decks: (decks ?? []) as Deck[],
        createDeck: createMutation.mutateAsync,
        updateDeck: updateMutation.mutateAsync,
        deleteDeck: deleteMutation.mutateAsync,
        isLoading,
        error,
    };
}
