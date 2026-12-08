import AppLayout from '../../components/AppLayout';
import CardsIndexView from '../../components/pokedex/CardsIndexView';
import type { CardListing } from '../../types/pokemon';

interface Props {
    listing: CardListing;
    q: string;
}

export default function CardsIndex({ listing, q }: Props) {
    return (
        <AppLayout active="/cartas">
            <CardsIndexView listing={listing} q={q} />
        </AppLayout>
    );
}
