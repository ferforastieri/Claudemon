const topics = [
    { name: 'Pokédex', description: 'Pokémon, tipos, habilidades e evoluções.' },
    { name: 'Competitivo', description: 'Builds, times, metagame e cálculos de dano.' },
    { name: 'TCG', description: 'Cartas e expansões do TCG tradicional e Pocket.' },
    { name: 'Notícias', description: 'Novidades com fontes e datas de publicação.' },
];

export default function Welcome() {
    return (
        <main className="min-h-dvh bg-slate-950 px-6 py-12 text-slate-100 sm:py-20">
            <div className="mx-auto max-w-4xl">
                <p className="text-sm font-semibold tracking-widest text-emerald-400">CLAUDEMON</p>
                <h1 className="mt-6 max-w-3xl text-4xl font-bold tracking-tight sm:text-6xl">
                    Seu próximo encontro com o universo Pokémon.
                </h1>
                <p className="mt-6 max-w-2xl text-lg text-slate-300">
                    Um assistente para explorar Pokémon, entender estratégias e acompanhar novidades.
                </p>
                <p className="mt-8 rounded-xl border border-emerald-400/20 bg-emerald-400/5 p-4 text-emerald-200">
                    Estamos preparando o Claudemon. O assistente e as consultas ainda não estão disponíveis.
                </p>
                <section aria-label="Áreas do Claudemon" className="mt-10 grid gap-4 sm:grid-cols-2">
                    {topics.map((topic) => (
                        <article key={topic.name} className="rounded-2xl border border-slate-800 p-6">
                            <h2 className="text-xl font-semibold">{topic.name}</h2>
                            <p className="mt-2 text-slate-400">{topic.description}</p>
                        </article>
                    ))}
                </section>
            </div>
        </main>
    );
}
