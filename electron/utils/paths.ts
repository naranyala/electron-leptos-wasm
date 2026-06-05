import { app } from 'electron';
import path from 'node:path';

export const Paths = {
    // The root of the application source
    root: process.env.APP_ROOT || path.join(__dirname, '..'),
    
    // User data folder (e.g., %AppData%/your-app on Windows)
    // This is where you store databases, logs, and config files
    userData: app.getPath('userData'),
    
    // Path for the vector database/storage
    storage: path.join(app.getPath('userData'), 'storage'),
    
    // Path for application logs
    logs: path.join(app.getPath('userData'), 'logs'),
    
    // Path for the user configuration file
    config: path.join(app.getPath('userData'), 'config.json'),
};
