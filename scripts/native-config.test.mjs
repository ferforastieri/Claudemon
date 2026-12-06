import assert from 'node:assert/strict';
import test from 'node:test';
import { releaseConfig } from './native-config.mjs';

const identifier = 'com.example.claudemon';
test('release requires explicit deployment settings', () => {
    assert.throws(() => releaseConfig({}));
});
test('release rejects insecure URLs and embedded credentials', () => {
    for (const url of [
        'http://example.com',
        'https://user:pass@example.com',
        'https://example.com?token=secret',
        'https://claudemon.invalid',
        'https://localhost',
    ]) {
        assert.throws(() => releaseConfig({ CLAUDEMON_PORTAL_URL: url, CLAUDEMON_APP_IDENTIFIER: identifier }));
    }
});
test('release points to the hosted Inertia portal without granting IPC', () => {
    assert.deepEqual(
        releaseConfig({ CLAUDEMON_PORTAL_URL: 'https://example.com', CLAUDEMON_APP_IDENTIFIER: identifier }),
        {
            identifier,
            build: { frontendDist: 'https://example.com/' },
        },
    );
});
