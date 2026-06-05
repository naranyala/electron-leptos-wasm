import fs from 'node:fs';
import path from 'node:path';
import { Paths } from './paths';

enum LogLevel {
    INFO = 'INFO',
    WARN = 'WARN',
    ERROR = 'ERROR',
    DEBUG = 'DEBUG',
}

export class Logger {
    private static instance: Logger;

    private constructor() {
        // Ensure logs directory exists
        if (!fs.existsSync(Paths.logs)) {
            fs.mkdirSync(Paths.logs, { recursive: true });
        }
    }

    public static getInstance(): Logger {
        if (!Logger.instance) {
            Logger.instance = new Logger();
        }
        return Logger.instance;
    }

    private log(level: LogLevel, message: string, ...args: any[]) {
        const timestamp = new Date().toISOString();
        const formattedMsg = `[${timestamp}] [${level}] ${message} ${args.length ? JSON.stringify(args) : ''}\\n`;
        
        // 1. Print to console for dev
        console.log(formattedMsg.trim());

        // 2. Write to file for production
        const logFile = path.join(Paths.logs, 'app.log');
        fs.appendFileSync(logFile, formattedMsg, 'utf-8');
    }

    info(msg: string, ...args: any[]) { this.log(LogLevel.INFO, msg, ...args); }
    warn(msg: string, ...args: any[]) { this.log(LogLevel.WARN, msg, ...args); }
    error(msg: string, ...args: any[]) { this.log(LogLevel.ERROR, msg, ...args); }
    debug(msg: string, ...args: any[]) { this.log(LogLevel.DEBUG, msg, ...args); }
}

export const logger = Logger.getInstance();
