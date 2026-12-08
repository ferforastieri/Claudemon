import type { VisualDirection } from '../lib/direction';
import DirectionChat from './DirectionChat';
import DirectionFrame from './DirectionFrame';
import type { VisualChat } from './DirectionSidebar';

export default function DirectionHome({
    direction,
    chat,
    authenticated,
}: {
    direction: VisualDirection;
    chat: VisualChat | null;
    authenticated: boolean;
}) {
    return (
        <DirectionFrame direction={direction} active="/" chat={chat} authenticated={authenticated} fit>
            <DirectionChat direction={direction} chat={chat} authenticated={authenticated} />
        </DirectionFrame>
    );
}
