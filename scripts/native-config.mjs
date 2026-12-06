export function releaseConfig(env) {
    if (!env.CLAUDEMON_PORTAL_URL || !env.CLAUDEMON_APP_IDENTIFIER) {
        throw new Error('Defina CLAUDEMON_PORTAL_URL e CLAUDEMON_APP_IDENTIFIER antes do build.');
    }
    const url = new URL(env.CLAUDEMON_PORTAL_URL);
    if (
        url.protocol !== 'https:' ||
        url.username ||
        url.password ||
        url.search ||
        url.hash ||
        url.hostname === 'localhost' ||
        url.hostname.endsWith('.invalid')
    ) {
        throw new Error('O portal de release deve usar HTTPS, sem credenciais, query ou fragmento.');
    }
    if (!/^[a-zA-Z][a-zA-Z0-9-]*(\.[a-zA-Z][a-zA-Z0-9-]*){2,}$/.test(env.CLAUDEMON_APP_IDENTIFIER)) {
        throw new Error('Use um identificador reverse-DNS válido, por exemplo com.suaempresa.claudemon.');
    }
    return {
        identifier: env.CLAUDEMON_APP_IDENTIFIER,
        build: { frontendDist: url.href },
    };
}
