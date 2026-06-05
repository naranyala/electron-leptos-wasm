import fs from 'node:fs';
import path from 'node:path';
import { Paths } from './paths';

export interface AppConfig {
    theme: 'light' | 'dark' | 'system';
    apiKey: string;
    modelName: string;
    temperature: number;
    lastOpenedFile?: string;
}

const DEFAULT_CONFIG: AppConfig = {
    theme: 'system',
    apiKey: '',
    modelName: 'gpt-4o',
    temperature: 0.7,
};

export class ConfigManager {
    private config: AppConfig;

    constructor() {
        this.config = this.load();
    }

    private load(): AppConfig {
        try {
            if (fs.existsSync(Paths.config)) {
                const data = fs.readFileSync(Paths.config, 'utf-8');
                return { ...DEFAULT_CONFIG, ...JSON.parse(data) };
            }
        } catch (e) {
            console.error('Failed to load config, using defaults:', e);
        }
        return { ...DEFAULT_CONFIG };
    }

    get<K extends keyof AppConfig>(key: K): AppConfig[K] {
        return this.config[key];
    }

    set<K extends keyof AppConfig>(key: K, value: AppConfig[K]): void {
        this.config[key] = value;
        this.save();
    }

    private save(): void {
        try {
            // Ensure directory exists
            const dir = path.dirname(Paths.config);
            if (!fs.existsSync(dir)) {
                fs.mkdirSync(dir, { recursive: true });
            }
            fs.writeFileSync(Paths.config, JSON.stringify(this.config, null, 2), 'utf-8');
        } catch (e) {
            console.error('Failed to save config:', e);
        }
    }
}

export const configManager = new ConfigManager();
