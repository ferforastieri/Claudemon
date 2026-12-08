import type { VisualChat } from '../DirectionSidebar';
import B3Chat from './B3Chat';
import B3Frame from './B3Frame';

export default function B3Home({ chat, authenticated }: { chat: VisualChat | null; authenticated: boolean }) {
    return (
        <B3Frame active="/" chat={chat} authenticated={authenticated}>
            <B3Chat chat={chat} authenticated={authenticated} />
        </B3Frame>
    );
}
