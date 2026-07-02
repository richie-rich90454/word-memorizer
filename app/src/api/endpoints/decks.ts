import {api} from '../client';
import type {Deck} from '../types';
export function createDeck(profileId: number, name: string, sourceLang: string, targetLang: string): Promise<Deck>{
    return api.invoke<Deck>('create_deck', {profileId: String(profileId), name, sourceLang, targetLang});
}
export function listDecks(profileId: number): Promise<Deck[]>{
    return api.invoke<Deck[]>('list_decks', {profileId: String(profileId)});
}
export function getDeck(id: number): Promise<Deck|null>{
    return api.invoke<Deck|null>('get_deck', {id: String(id)});
}
export function updateDeck(id: number, name: string): Promise<void>{
    return api.invoke<void>('update_deck', {id: String(id), name});
}
export function deleteDeck(id: number): Promise<void>{
    return api.invoke<void>('delete_deck', {id: String(id)});
}
