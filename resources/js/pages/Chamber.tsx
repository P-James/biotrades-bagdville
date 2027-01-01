import { Head, Link, router, useForm, usePage } from '@inertiajs/react';
import { useEffect, useMemo, useRef, useState, type FormEvent, type KeyboardEvent } from 'react';

import { createChamber, type Chamber as Scene } from '../game/chamber';
import { characterNames, characters, type Character } from '../game/fortune';
import type { ChamberPick, ConfidenceLevel, Entry, Me, Player } from '../game/types';

interface Props {
    picks: ChamberPick[];
    leaderboard: Player[];
    me: Me | null;
    picksLeft: number | null;
    entry: Entry;
    confidenceLevels: ConfidenceLevel[];
}

type Tab = 'summon' | 'leaderboard';

export default function Chamber({ picks, leaderboard, me, picksLeft, entry, confidenceLevels }: Props) {
    const host = useRef<HTMLDivElement>(null);
    const scene = useRef<Scene | null>(null);
    const panel = useRef<HTMLElement>(null);
    const [selected, setSelected] = useState<ChamberPick | null>(null);
    const [tab, setTab] = useState<Tab>(me && entry.open && picksLeft ? 'summon' : 'leaderboard');
    const [sheetOpen, setSheetOpen] = useState(false);
    const [loading, setLoading] = useState(true);
    const [rulesOpen, setRulesOpen] = useState(false);
    const { toast } = usePage().flash as { toast?: unknown };

    useEffect(() => {
        let cancelled = false;
        let created: Scene | null = null;
        const coveredRight = () => {
            const element = panel.current;
            // On phones the panel is a sheet along the bottom instead.
            if (!element || window.innerWidth < 768) return 0;
            return Math.max(0, window.innerWidth - element.getBoundingClientRect().left);
        };
        void createChamber(host.current!, picks, setSelected, coveredRight).then((chamber) => {
            if (cancelled) {
                chamber.destroy();
                return;
            }
            created = chamber;
            scene.current = chamber;
            setLoading(false);
        });
        return () => {
            cancelled = true;
            created?.destroy();
            scene.current = null;
        };
    }, [picks]);

    const mine = picks.filter((pick) => pick.mine);

    return (
        <>
            <Head title="The Biotrades Chamber" />
            <div className="fixed inset-0 overflow-hidden bg-[#140d0a] font-['Pixelify_Sans'] text-[#3b2a1a] select-none">
                <div ref={host} className="absolute inset-0" />
                {loading && (
                    <div className="absolute inset-0 grid place-items-center text-xl text-[#f3e6c6]">
                        Opening the chamber doors…
                    </div>
                )}

                <header className="pointer-events-none absolute inset-x-3 top-3 flex items-start justify-between gap-3">
                    <div className="pointer-events-auto flex min-w-0 flex-col items-start gap-2">
                        <div className="banner">
                            <span aria-hidden>🏰</span> Bagdville Castle · Biotrades Chamber
                        </div>
                        {!loading && picks.length > 0 && (
                            <div className="flex w-[min(21rem,calc(100vw-1.5rem))] items-start gap-2">
                                {mine.length > 0 && (
                                    <button
                                        type="button"
                                        className="chip shrink-0"
                                        onClick={() => {
                                            scene.current?.focusCamp(mine[0].player);
                                            setSheetOpen(false);
                                        }}
                                    >
                                        <span aria-hidden>⛺</span> My camp
                                    </button>
                                )}
                                <Finder
                                    picks={picks}
                                    onCamp={(player) => {
                                        scene.current?.focusCamp(player);
                                        setSelected(null);
                                        setSheetOpen(false);
                                    }}
                                    onPick={(pick) => {
                                        scene.current?.focus(pick.id);
                                        setSelected(pick);
                                        setSheetOpen(false);
                                    }}
                                />
                            </div>
                        )}
                    </div>
                    <div className="pointer-events-auto flex items-center gap-2 md:mr-[372px]">
                        <button
                            type="button"
                            className="chip max-md:px-2"
                            aria-label="Rules"
                            onClick={() => setRulesOpen(true)}
                        >
                            <span aria-hidden>📜</span>
                            <span aria-hidden className="max-md:hidden">
                                Rules
                            </span>
                        </button>
                        {me ? (
                            <>
                                {me.isAdmin && (
                                    <Link href="/admin" className="chip">
                                        Royal Auditor
                                    </Link>
                                )}
                                <div className="chip">
                                    {me.avatar && <img src={me.avatar} alt="" className="h-6 w-6 rounded-full" />}
                                    <span className="max-w-[9rem] truncate">{me.name}</span>
                                    <button type="button" className="underline" onClick={() => router.post('/logout')}>
                                        Leave
                                    </button>
                                </div>
                            </>
                        ) : (
                            <a href="/auth/discord/redirect" className="chip whitespace-nowrap">
                                Enter with Discord
                            </a>
                        )}
                    </div>
                </header>

                {typeof toast === 'string' && (
                    <div role="status" className="toast">
                        {toast}
                    </div>
                )}

                {selected && <PickCard pick={selected} onClose={() => setSelected(null)} />}

                {rulesOpen && <Rules entry={entry} onClose={() => setRulesOpen(false)} />}

                <aside
                    ref={panel}
                    className={`panel ${sheetOpen ? 'max-md:translate-y-0' : 'max-md:translate-y-[calc(100%-3.75rem)]'}`}
                >
                    <div className="stone-frame flex h-full flex-col">
                        <div className="flex items-center gap-1">
                            <button
                                type="button"
                                className="mr-1 grid h-9 w-9 place-items-center rounded text-[#f3e6c6] md:hidden"
                                aria-label={sheetOpen ? 'Lower the panel' : 'Raise the panel'}
                                onClick={() => setSheetOpen(!sheetOpen)}
                            >
                                {sheetOpen ? '▾' : '▴'}
                            </button>
                            <TabButton active={tab === 'summon'} onClick={() => (setTab('summon'), setSheetOpen(true))}>
                                {!me ? 'Enter' : entry.open && picksLeft ? 'Choose Thy Pick' : 'Thy Champions'}
                            </TabButton>
                            <TabButton
                                active={tab === 'leaderboard'}
                                onClick={() => (setTab('leaderboard'), setSheetOpen(true))}
                            >
                                Leaderboard
                            </TabButton>
                        </div>
                        <div className="parchment mt-2 min-h-0 flex-1 overflow-y-auto p-4">
                            {tab === 'summon' ? (
                                <Summon
                                    me={me}
                                    entry={entry}
                                    picksLeft={picksLeft ?? 0}
                                    mine={mine}
                                    levels={confidenceLevels}
                                    onFocus={(pick) => {
                                        scene.current?.focus(pick.id);
                                        setSelected(pick);
                                        setSheetOpen(false);
                                    }}
                                />
                            ) : (
                                <Leaderboard players={leaderboard} />
                            )}
                        </div>
                    </div>
                </aside>
            </div>
        </>
    );
}

type Found = { kind: 'player'; player: string; tickers: string[] } | { kind: 'pick'; pick: ChamberPick };

/** A search box for players by name and picks by ticker, which takes the view to whatever is chosen. */
function Finder({
    picks,
    onCamp,
    onPick,
}: {
    picks: ChamberPick[];
    onCamp: (player: string) => void;
    onPick: (pick: ChamberPick) => void;
}) {
    const [query, setQuery] = useState('');
    const [active, setActive] = useState(0);
    const term = query.trim().toLowerCase().replace(/^\$/, '');

    const found = useMemo((): Found[] => {
        if (!term) return [];
        const players = new Map<string, string[]>();
        for (const pick of picks) players.set(pick.player, [...(players.get(pick.player) ?? []), pick.ticker]);

        const byName = [...players.entries()]
            .filter(([player]) => player.toLowerCase().includes(term))
            .sort(
                ([a], [b]) =>
                    Number(!a.toLowerCase().startsWith(term)) - Number(!b.toLowerCase().startsWith(term)) ||
                    a.localeCompare(b),
            )
            .map(([player, tickers]): Found => ({ kind: 'player', player, tickers }));
        const byTicker = picks
            .filter((pick) => pick.ticker.toLowerCase().startsWith(term))
            .sort((a, b) => a.ticker.localeCompare(b.ticker) || b.gain - a.gain)
            .map((pick): Found => ({ kind: 'pick', pick }));

        return [...byName, ...byTicker].slice(0, 8);
    }, [picks, term]);

    function choose(result: Found | undefined) {
        if (!result) return;
        if (result.kind === 'player') onCamp(result.player);
        else onPick(result.pick);
        setQuery('');
        (document.activeElement as HTMLElement | null)?.blur();
    }

    function onKeyDown(event: KeyboardEvent<HTMLInputElement>) {
        if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
            event.preventDefault();
            const step = event.key === 'ArrowDown' ? 1 : -1;
            setActive((index) => (index + step + found.length) % Math.max(found.length, 1));
        } else if (event.key === 'Enter') {
            event.preventDefault();
            choose(found[active]);
        } else if (event.key === 'Escape') {
            setQuery('');
        }
    }

    return (
        <div className="relative min-w-0 flex-1">
            <input
                type="search"
                value={query}
                onChange={(event) => (setQuery(event.target.value), setActive(0))}
                onKeyDown={onKeyDown}
                placeholder="Player or $TICKER"
                aria-label="Find a player or ticker"
                aria-expanded={found.length > 0}
                aria-controls="finder-results"
                role="combobox"
                autoComplete="off"
                className="search"
            />
            {term && (
                <ul id="finder-results" role="listbox" className="finder-results">
                    {found.length === 0 && <li className="px-3 py-2 text-sm opacity-80">No one by that name here.</li>}
                    {found.map((result, index) => (
                        <li
                            key={result.kind === 'player' ? `p-${result.player}` : `t-${result.pick.id}`}
                            role="option"
                            aria-selected={index === active}
                        >
                            <button
                                type="button"
                                className={`row w-full ${index === active ? 'bg-[rgb(160_120_60/0.18)]' : ''}`}
                                onMouseEnter={() => setActive(index)}
                                onClick={() => choose(result)}
                            >
                                {result.kind === 'player' ? (
                                    <>
                                        <span aria-hidden>⛺</span>
                                        <span className="shrink-0 font-bold">{result.player}</span>
                                        <span className="min-w-0 flex-1 truncate text-right font-['VT323'] text-lg opacity-80">
                                            {result.tickers.map((ticker) => `$${ticker}`).join(' ')}
                                        </span>
                                    </>
                                ) : (
                                    <>
                                        <span className="font-bold">${result.pick.ticker}</span>
                                        <span className="flex-1 truncate text-sm opacity-80">{result.pick.player}</span>
                                        <Change value={result.pick.gain} />
                                    </>
                                )}
                            </button>
                        </li>
                    ))}
                </ul>
            )}
        </div>
    );
}

function TabButton({ active, onClick, children }: { active: boolean; onClick: () => void; children: string }) {
    return (
        <button type="button" onClick={onClick} className={`tab ${active ? 'tab-active' : ''}`}>
            {children}
        </button>
    );
}

function Summon({
    me,
    entry,
    picksLeft,
    mine,
    levels,
    onFocus,
}: {
    me: Me | null;
    entry: Entry;
    picksLeft: number;
    mine: ChamberPick[];
    levels: ConfidenceLevel[];
    onFocus: (pick: ChamberPick) => void;
}) {
    const { errors } = usePage().props as { errors: Record<string, string> };

    if (!me) {
        return (
            <div className="space-y-3 text-center">
                <h2 className="text-2xl font-bold">Enter the Chamber</h2>
                <p>
                    Pick up to three biotech, pharma or medtech stocks. If one doubles at any moment in 2027, its
                    champion becomes a Bagdville Legend.
                </p>
                <a href="/auth/discord/redirect" className="btn-discord">
                    Enter with Discord
                </a>
                <p className="text-sm opacity-80">
                    We only ask Discord for your username and avatar. Never your email.
                </p>
            </div>
        );
    }

    const newYork = { month: 'short', day: 'numeric', timeZone: 'America/New_York' } as const;
    const closes = new Date(new Date(entry.closesAt).getTime() - 1000).toLocaleDateString(undefined, newYork);
    const opens = new Date(entry.opensAt).toLocaleDateString(undefined, newYork);
    const changeable = new Date() < new Date(entry.changesCloseAt);
    const lockedAt = new Date(entry.changesCloseAt).toLocaleString(undefined, {
        ...newYork,
        hour: 'numeric',
        minute: '2-digit',
    });

    return (
        <div className="space-y-4">
            {entry.open && picksLeft > 0 ? (
                <SummonForm
                    levels={levels}
                    picksLeft={picksLeft}
                    closes={closes}
                    late={new Date(entry.revealsAt) <= new Date()}
                />
            ) : (
                <p className="text-center">
                    {!entry.open && new Date(entry.opensAt) > new Date()
                        ? `The chamber doors open on ${opens}.`
                        : picksLeft > 0
                          ? 'The chamber doors have closed for 2027.'
                          : 'All three of your champions stand in the chamber.'}
                </p>
            )}
            {mine.length > 0 && (
                <div>
                    <h3 className="mb-1 text-lg font-bold">Thy champions</h3>
                    {changeable && (
                        <p className="mb-2 text-sm">
                            Until trading opens at {lockedAt} (New York) you may change a champion's confidence or
                            dismiss it to pick again.
                        </p>
                    )}
                    <ul className="space-y-1">
                        {mine.map((pick) => (
                            <li key={pick.id}>
                                <button type="button" className="row w-full" onClick={() => onFocus(pick)}>
                                    <span className="font-bold">
                                        {pick.died_on && <span title="Fallen">💀 </span>}${pick.ticker}
                                    </span>
                                    <span className="text-sm opacity-80">{pick.confidence.title}</span>
                                    <Change value={pick.gain} />
                                </button>
                                {changeable && <PickChanger pick={pick} levels={levels} />}
                            </li>
                        ))}
                    </ul>
                    {errors.pick && <p className="mt-1 text-sm text-[#9b1c1c]">{errors.pick}</p>}
                </div>
            )}
        </div>
    );
}

/** Before picks lock: a confidence picker and a button to dismiss the champion. */
function PickChanger({ pick, levels }: { pick: ChamberPick; levels: ConfidenceLevel[] }) {
    return (
        <div className="flex items-center gap-2 px-1 pb-1">
            <select
                aria-label={`Confidence in $${pick.ticker}`}
                value={pick.confidence.id}
                onChange={(event) =>
                    router.put(
                        `/picks/${pick.id}`,
                        { confidence_level_id: Number(event.target.value) },
                        { preserveScroll: true },
                    )
                }
                className="field min-w-0 flex-1 py-1 text-sm"
            >
                {levels.map((level) => (
                    <option key={level.id} value={level.id}>
                        {level.percent}% · {level.title}
                    </option>
                ))}
            </select>
            <button
                type="button"
                className="shrink-0 text-sm underline"
                onClick={() => {
                    if (window.confirm(`Dismiss your $${pick.ticker} champion? You can pick another stock.`)) {
                        router.delete(`/picks/${pick.id}`, { preserveScroll: true });
                    }
                }}
            >
                Dismiss
            </button>
        </div>
    );
}

function SummonForm({
    levels,
    picksLeft,
    closes,
    late,
}: {
    levels: ConfidenceLevel[];
    picksLeft: number;
    closes: string;
    late: boolean;
}) {
    const { data, setData, post, processing, errors, reset } = useForm({
        ticker: '',
        confidence_level_id: levels[Math.max(0, levels.length - 2)]?.id ?? 0,
        character: 'male' as Character,
    });
    const levelIndex = Math.max(
        0,
        levels.findIndex((level) => level.id === data.confidence_level_id),
    );
    const level = levels[levelIndex];

    function submit(event: FormEvent) {
        event.preventDefault();
        post('/picks', { preserveScroll: true, onSuccess: () => reset('ticker') });
    }

    return (
        <form onSubmit={submit} className="space-y-4">
            <div className="text-center">
                <h2 className="text-2xl font-bold">Choose Thy Pick</h2>
                <p className="ribbon">
                    Picks remaining: {picksLeft} of 3 · doors close end of {closes} (New York)
                </p>
                {late && (
                    <p className="mt-2 text-sm">
                        🐌 Everyone's picks are revealed now, so a pick made today wears the <b>Fashionably Late</b>{' '}
                        badge all year.
                    </p>
                )}
            </div>

            <label className="block">
                <span className="mb-1 block font-bold">Ticker</span>
                <input
                    value={data.ticker}
                    onChange={(event) => setData('ticker', event.target.value.toUpperCase())}
                    placeholder="e.g. MRNA"
                    autoCapitalize="characters"
                    autoComplete="off"
                    maxLength={10}
                    className="field"
                />
                {errors.ticker && <span className="mt-1 block text-sm text-[#9b1c1c]">{errors.ticker}</span>}
            </label>

            <label className="block">
                <span className="mb-1 block font-bold">Confidence</span>
                <input
                    type="range"
                    min={0}
                    max={levels.length - 1}
                    value={levelIndex}
                    onChange={(event) => setData('confidence_level_id', levels[Number(event.target.value)].id)}
                    className="w-full accent-[#3f8f3a]"
                />
                <span className="badge">
                    {level?.percent}% · {level?.title}
                </span>
            </label>

            <fieldset>
                <legend className="mb-1 font-bold">Choose thy champion</legend>
                <div className="grid grid-cols-4 gap-2">
                    {characters.map((character) => (
                        <button
                            key={character}
                            type="button"
                            title={characterNames[character]}
                            aria-pressed={data.character === character}
                            onClick={() => setData('character', character)}
                            className={`portrait ${data.character === character ? 'portrait-active' : ''}`}
                            style={{ backgroundImage: `url(/game/characters/${character}_base.png)` }}
                        >
                            <span className="sr-only">{characterNames[character]}</span>
                        </button>
                    ))}
                </div>
                <span className="mt-1 block text-center text-sm">{characterNames[data.character]}</span>
            </fieldset>

            <button type="submit" disabled={processing || !data.ticker} className="btn-summon">
                {processing ? 'Summoning…' : 'Summon Champion'}
            </button>
        </form>
    );
}

function Leaderboard({ players }: { players: Player[] }) {
    if (players.length === 0) {
        return <p className="text-center">The chamber is empty. Be the first to summon a champion.</p>;
    }

    return (
        <ol className="space-y-1">
            {players.map((player, index) => (
                <li key={`${player.name}-${index}`} className="row">
                    <span className="w-6 text-right font-bold">{index + 1}</span>
                    {player.avatar ? (
                        <img src={player.avatar} alt="" className="h-7 w-7 rounded-full" />
                    ) : (
                        <span className="grid h-7 w-7 place-items-center rounded-full bg-[#b89a66] font-bold text-[#fff6dc]">
                            {player.name.slice(0, 1).toUpperCase()}
                        </span>
                    )}
                    <span className="flex-1 truncate">{player.name}</span>
                    <Change value={player.score} />
                </li>
            ))}
        </ol>
    );
}

function Rules({ entry, onClose }: { entry: Entry; onClose: () => void }) {
    useEffect(() => {
        const close = (event: globalThis.KeyboardEvent) => event.key === 'Escape' && onClose();
        window.addEventListener('keydown', close);
        return () => window.removeEventListener('keydown', close);
    }, [onClose]);

    const newYork = { month: 'short', day: 'numeric', timeZone: 'America/New_York' } as const;
    const start = new Date(`${entry.startDate}T12:00:00Z`).toLocaleDateString(undefined, newYork);
    const closes = new Date(new Date(entry.closesAt).getTime() - 1000).toLocaleDateString(undefined, newYork);
    const reveals = new Date(entry.revealsAt).toLocaleDateString(undefined, newYork);
    const dollars = `$${entry.creditedDollars.toLocaleString('en-US')}`;
    const death = `${Math.round(entry.deathDrawdown * 100)}%`;

    return (
        <div className="rules" onClick={onClose}>
            <div
                className="stone-frame flex flex-col"
                role="dialog"
                aria-modal="true"
                aria-labelledby="rules-title"
                onClick={(event) => event.stopPropagation()}
            >
                <div className="parchment relative min-h-0 overflow-y-auto p-5">
                    <button
                        type="button"
                        onClick={onClose}
                        className="absolute top-2 right-3 text-2xl"
                        aria-label="Close"
                    >
                        ×
                    </button>
                    <h2 id="rules-title" className="text-2xl font-bold">
                        📜 Laws of the Biotrades Chamber
                    </h2>
                    <p className="mt-1">
                        Pick the healthcare stocks you think can double this year. The closer each one gets to double,
                        the more glory you earn.
                    </p>

                    <h3>⚔️ Summoning thy champions</h3>
                    <ul className="list-disc pl-5">
                        <li>Pick up to 3 different stocks. Each becomes a champion standing in your camp.</li>
                        <li>
                            Only biotech, pharma and medtech companies listed on a US exchange may enter, going by how
                            the SEC classifies them.
                        </li>
                        <li>Picks are open until the end of {closes}, New York time.</li>
                        <li>Every pick is measured from the {start} closing price, no matter which day you enter.</li>
                        <li>
                            Until trading opens on {reveals}, you may change a pick's confidence or dismiss it and pick
                            again. After that, picks are sealed in stone.
                        </li>
                        <li>Your confidence level is just for show. It doesn't change your score.</li>
                    </ul>

                    <h3>🔒 Sealed until the first close</h3>
                    <ul className="list-disc pl-5">
                        <li>Everyone's tickers stay hidden until the market closes on {reveals}.</li>
                        <li>
                            Picks made after that can see everyone else's, so they wear the 🐌 Fashionably Late badge
                            all year.
                        </li>
                    </ul>

                    <h3>📈 How a high counts</h3>
                    <ul className="list-disc pl-5">
                        <li>
                            Each pick scores its best gain over the {start} close. Only trading days after the day you
                            entered count.
                        </li>
                        <li>Premarket, regular hours and after hours all count. We assume you sold the exact top.</li>
                        <li>
                            A high only counts at a price where at least {dollars} of shares traded at that price or
                            above, so one stray trade can't crown you.
                        </li>
                        <li>The chamber updates every trading day evening, after 8pm New York time.</li>
                    </ul>

                    <h3>👑 The double</h3>
                    <ul className="list-disc pl-5">
                        <li>A pick's score stops at +100%. Realistic doubles beat moonshots.</li>
                        <li>The Royal Auditor checks every double before it counts.</li>
                        <li>Once a pick has doubled, it's safe forever: it can't die.</li>
                        <li>Reverse splits don't count as doubles.</li>
                    </ul>

                    <h3>💀 Death</h3>
                    <ul className="list-disc pl-5">
                        <li>
                            If a pick closes {death} or more below its highest point since you entered, it dies. The{' '}
                            {start} close counts as its first high.
                        </li>
                        <li>
                            A dead pick becomes a ghost and loses its gains. It can never be revived, even if the stock
                            recovers.
                        </li>
                    </ul>

                    <h3>🏆 The leaderboard</h3>
                    <ul className="list-disc pl-5">
                        <li>Your score is your picks' scores added together, up to +300% with three doubles.</li>
                        <li>When scores tie, whoever doubled first ranks higher.</li>
                        <li>
                            Glory tags mark how high a pick has climbed, and shame tags mark how low it has closed.
                            They're for bragging and mockery only.
                        </li>
                    </ul>
                </div>
            </div>
        </div>
    );
}

function PickCard({ pick, onClose }: { pick: ChamberPick; onClose: () => void }) {
    return (
        <div className="card">
            <div className="stone-frame">
                <div className="parchment relative p-4">
                    <button
                        type="button"
                        onClick={onClose}
                        className="absolute top-2 right-3 text-xl"
                        aria-label="Close"
                    >
                        ×
                    </button>
                    <div className="flex items-center gap-2">
                        {pick.avatar && <img src={pick.avatar} alt="" className="h-8 w-8 rounded-full" />}
                        <div>
                            <div className="font-bold">{pick.player}</div>
                            <div className="text-sm opacity-80">
                                {pick.confidence.percent}% · {pick.confidence.title}
                            </div>
                        </div>
                    </div>
                    {pick.sealed ? (
                        <p className="mt-3">
                            <span className="text-2xl font-bold">🔒 Sealed</span>
                            <br />
                            <span className="text-sm opacity-80">
                                Every pick is revealed when the market closes on Jan 4.
                            </span>
                        </p>
                    ) : (
                        <PickDetails pick={pick} />
                    )}
                </div>
            </div>
        </div>
    );
}

function PickDetails({ pick }: { pick: ChamberPick }) {
    return (
        <>
            <div className="mt-3 flex items-baseline justify-between gap-2">
                <span className="text-2xl font-bold">${pick.ticker}</span>
                <Change value={pick.gain} large />
            </div>
            <div className="truncate text-sm opacity-80">{pick.company}</div>
            <dl className="mt-2 grid grid-cols-2 gap-x-3 font-['VT323'] text-lg leading-tight">
                <dt>Entered</dt>
                <dd className="text-right">{pick.entered_on}</dd>
                <dt>Dec 31 close</dt>
                <dd className="text-right">${pick.start_price.toFixed(2)}</dd>
                <dt>Latest close</dt>
                <dd className="text-right">${pick.price.toFixed(2)}</dd>
                <dt>Lowest close</dt>
                <dd className="text-right">{(pick.lowest_gain * 100).toFixed(1)}%</dd>
                <dt>Score (best gain)</dt>
                <dd className="text-right">
                    {pick.score >= 0 ? '+' : ''}
                    {(pick.score * 100).toFixed(1)}%
                </dd>
            </dl>
            <div className="mt-2 flex flex-wrap gap-1">
                {pick.died_on && <span className="badge">💀 Fell on {pick.died_on}, gains lost</span>}
                {pick.late && (
                    <span className="badge" title="Picked after everyone's picks were revealed">
                        🐌 Fashionably Late
                    </span>
                )}
                {pick.crowned && <span className="badge">👑 Bagdville Legend</span>}
                {pick.awaiting_audit && <span className="badge">📜 Awaiting the Royal Auditor</span>}
                {pick.glory && !pick.crowned && <span className="badge">✨ {pick.glory}</span>}
                {pick.shame && <span className="badge">🌧️ {pick.shame}</span>}
                {pick.redemption && <span className="badge">🔥 Redemption Arc</span>}
                {pick.reverse_split && <span className="badge">👻 Reverse Split Wraith</span>}
            </div>
        </>
    );
}

function Change({ value, large }: { value: number; large?: boolean }) {
    return (
        <span
            className={`font-['VT323'] ${large ? 'text-3xl' : 'text-xl'} ${value >= 0 ? 'text-[#2f7d32]' : 'text-[#b3261e]'}`}
        >
            {value >= 0 ? '+' : ''}
            {(value * 100).toFixed(1)}%
        </span>
    );
}
