import type { VisualChat } from '../DirectionSidebar';
import B2Chat from './B2Chat';
import B2Frame from './B2Frame';

export default function B2Home({ chat, authenticated }: { chat: VisualChat | null; authenticated: boolean }) {
    return (
        <B2Frame active="/" chat={chat} authenticated={authenticated}>
            <B2Chat chat={chat} authenticated={authenticated} />
        </B2Frame>
    );
}
