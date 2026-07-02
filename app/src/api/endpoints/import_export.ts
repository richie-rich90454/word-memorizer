import {api} from '../client';
import type {ImportedCardDto} from '../types';
export function importCards(deckId: number, filePath: string, formatId: string, allowDuplicates: boolean): Promise<ImportedCardDto[]>{
    return api.invoke<ImportedCardDto[]>('import_cards', {deckId: String(deckId), filePath, formatId, allowDuplicates});
}
export function exportCards(deckIds: number[], destinationPath: string, formatId: string): Promise<string>{
    return api.invoke<string>('export_cards', {deckIds: deckIds.map(String), destinationPath, formatId});
}
