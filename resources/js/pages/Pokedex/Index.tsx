import AppLayout from '../../components/AppLayout';
import PokedexIndexView from '../../components/pokedex/PokedexIndexView';
import type { PokemonListing } from '../../types/pokemon';

interface Props {
    listing: PokemonListing;
    q: string;
}

export default function PokedexIndex({ listing, q }: Props) {
    return (
        <AppLayout active="/pokedex">
            <PokedexIndexView listing={listing} q={q} />
        </AppLayout>
    );
}
