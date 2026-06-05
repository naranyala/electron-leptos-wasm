import { ILLMProvider, IVectorStore, IEmbeddingProvider } from '../types/rag.types';

export class RAGManager {
    constructor(
        private llm: ILLMProvider,
        private vectorStore: IVectorStore,
        private embedding: IEmbeddingProvider
    ) {}

    async ask(question: string, onToken?: (token: string) => void) {
        // 1. Generate embedding for the user question
        const queryVector = await this.embedding.createEmbedding(question);

        // 2. Retrieve relevant context from vector store
        const contextDocs = await this.vectorStore.query(queryVector, 5);
        const contextText = contextDocs
            .map(doc => doc.metadata.text)
            .join('\\n\\n');

        // 3. Construct the Augmented Prompt
        const systemPrompt = `You are a helpful assistant. Use the following context to answer the user's question. 
If you don't know the answer based on the context, say you don't know.
\\n\\nContext:\\n${contextText}`;

        // 4. Generate response (Streaming if callback is provided)
        if (onToken) {
            return await this.llm.stream(question, systemPrompt, onToken);
        } else {
            return await this.llm.generate(question, systemPrompt);
        }
    }

    async indexDocument(id: string, text: string, metadata: Record<string, any>) {
        // Simple chunking logic (in production, use a recursive character splitter)
        const chunks = this.chunkText(text, 500);
        
        for (let i = 0; i < chunks.length; i++) {
            const vector = await this.embedding.createEmbedding(chunks[i]);
            await this.vectorStore.upsert(`${id}_${i}`, vector, { ...metadata, text: chunks[i] });
        }
    }

    private chunkText(text: string, size: number): string[] {
        return text.match(new RegExp('.{1,' + size + '}', 'g')) || [];
    }
}
