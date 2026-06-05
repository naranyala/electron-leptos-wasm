export interface LLMResponse {
    text: string;
    usage: {
        promptTokens: number;
        completionTokens: number;
    };
}

export interface Embedding {
    vector: number[];
    metadata: Record<string, any>;
}

export interface ILLMProvider {
    generate(prompt: string, systemPrompt?: string): Promise<LLMResponse>;
    stream(prompt: string, systemPrompt?: string, onToken: (token: string) => void): Promise<LLMResponse>;
}

export interface IVectorStore {
    upsert(id: string, vector: number[], metadata: Record<string, any>): Promise<void>;
    query(vector: number[], limit: number): Promise<Embedding[]>;
    delete(id: string): Promise<void>;
}

export interface IEmbeddingProvider {
    createEmbedding(text: string): Promise<number[]>;
}
