import { writeFileSync } from 'node:fs';
import { releaseConfig } from './native-config.mjs';

try {
    const config = releaseConfig(process.env);
    writeFileSync(
        new URL('../native/tauri.release.local.json', import.meta.url),
        JSON.stringify(config, null, 2) + '\n',
    );
    console.log('Configuração de release do Tauri gerada.');
} catch (error) {
    console.error(error.message);
    process.exitCode = 1;
}
