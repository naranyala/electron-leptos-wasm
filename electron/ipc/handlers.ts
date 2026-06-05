import { ipcMain, BrowserWindow } from 'electron';
import { RAGManager } from '../services/rag.manager';
import { ILLMProvider, IVectorStore, IEmbeddingProvider } from '../types/rag.types';

export function setupRAGHandlers(ragManager: RAGManager) {
    // handle indexing documents
    ipcMain.handle('rag:index', async (_, { id, text, metadata }) => {
        try {
            await ragManager.indexDocument(id, text, metadata);
            return { success: true };
        } catch (e: any) {
            return { success: false, error: e.message };
        }
    });

    // handle streaming chat
    ipcMain.handle('rag:ask-stream', async (event, question) => {
        const webContents = event.sender;
        try {
            await ragManager.ask(question, (token) => {
                webContents.send('rag:token', token);
            });
            webContents.send('rag:done');
            return { success: true };
        } catch (e: any) {
            webContents.send('rag:error', e.message);
            return { success: false, error: e.message };
        }
    });
}
