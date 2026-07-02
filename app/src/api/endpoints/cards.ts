import {api} from '../client';
import type {Card, WordEntry} from '../types';
export function createCard(deckId: number, spelling: string, data: WordEntry, audioUrls: string[], imageUrls: string[]): Promise<Card>{
    return api.invoke<Card>('create_card', {
        deckId: String(deckId),
        spelling,
        data: JSON.stringify(data),
        audioUrls: JSON.stringify(audioUrls),
        imageUrls: JSON.stringify(imageUrls)
    });
}
export function listCards(deckId: number): Promise<Card[]>{
    return api.invoke<Card[]>('list_cards', {deckId: String(deckId)});
}
export function getCard(id: number): Promise<Card|null>{
    return api.invoke<Card|null>('get_card', {id: String(id)});
}
export function updateCard(id: number, spelling: string, data: WordEntry): Promise<void>{
    return api.invoke<void>('update_card', {id: String(id), spelling, data: JSON.stringify(data)});
}
export function deleteCard(id: number): Promise<void>{
    return api.invoke<void>('delete_card', {id: String(id)});
}
