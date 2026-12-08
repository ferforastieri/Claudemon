import AppLayout from '../../components/AppLayout';
import CompetitiveIndexView from '../../components/pokedex/CompetitiveIndexView';

interface Period {
    id: number;
    generation: string;
    format: string;
    month: string;
    rating: string;
    cutoff: number;
    battles: number;
    sourceUrl: string;
    fetchedAt: string;
}

interface Usage {
    id: number;
    rank: number;
    name: string;
    pokemonId: number | null;
    usage: number;
    rawCount: number;
    delta: number | null;
}

interface Data {
    periods: Period[];
    selected: Period | null;
    usage: Usage[];
}

interface Filters {
    generation: string;
    format: string;
    month: string;
    rating: string;
}

export default function CompetitiveIndex({ data, filters }: { data: Data; filters: Filters }) {
    return (
        <AppLayout active="/competitivo" variant="nav">
            <CompetitiveIndexView data={data} filters={filters} />
        </AppLayout>
    );
}
