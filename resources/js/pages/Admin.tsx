import { Head, Link, router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

interface Level {
    id: number;
    percent: number;
    title: string;
    picks_count: number;
}

interface Tier {
    id: number;
    kind: 'glory' | 'shame';
    threshold: number;
    name: string;
}

interface Day {
    id: number;
    traded_on: string;
    start_price: number;
    high: number;
    close: number;
}

interface StockRow {
    stock: {
        id: number;
        ticker: string;
        name: string;
        start_price: number;
        latest_price: number;
        latest_gain: number;
        peak_gain: number;
        lowest_close_gain: number;
        priced_on: string | null;
        doubled_on: string | null;
        double_confirmed: boolean;
        reverse_split: boolean;
    };
    peak_day: Day | null;
    lowest_day: Day | null;
}

interface Props {
    confidenceLevels: Level[];
    tiers: Tier[];
    stocks: StockRow[];
}

const percent = (gain: number) => `${gain >= 0 ? '+' : ''}${(gain * 100).toFixed(1)}%`;

export default function Admin({ confidenceLevels, tiers, stocks }: Props) {
    const pending = stocks.filter((row) => row.stock.doubled_on && !row.stock.double_confirmed);

    return (
        <>
            <Head title="Royal Auditor" />
            <main className="min-h-screen bg-[#1b120e] p-3 font-['Pixelify_Sans'] text-[#3b2a1a] md:p-6">
                <div className="mx-auto max-w-4xl space-y-4">
                    <div className="flex flex-wrap items-center justify-between gap-2">
                        <h1 className="banner text-xl">📜 The Royal Auditor's Desk</h1>
                        <div className="flex gap-2">
                            <Link href="/admin/fortune-ladder" className="chip">
                                Fortune ladder
                            </Link>
                            <Link href="/" className="chip">
                                Back to the chamber
                            </Link>
                        </div>
                    </div>

                    <Section title="Doubles awaiting confirmation">
                        {pending.length === 0 ? (
                            <p>No stock is waiting to be crowned.</p>
                        ) : (
                            pending.map((row) => (
                                <div key={row.stock.id} className="mb-3 rounded border border-[#a88a52] p-2">
                                    <div className="font-bold">
                                        ${row.stock.ticker} doubled on {row.stock.doubled_on} · peak{' '}
                                        {percent(row.stock.peak_gain)}
                                    </div>
                                    {row.peak_day && <DayLine day={row.peak_day} label="Peak day" />}
                                    <div className="mt-2 flex flex-wrap gap-2">
                                        <button
                                            type="button"
                                            className="btn-small bg-[#2d6b2a] text-white"
                                            onClick={() =>
                                                router.post(`/admin/stocks/${row.stock.id}/double-confirmation`)
                                            }
                                        >
                                            👑 Confirm the double
                                        </button>
                                        {row.peak_day && <RemoveDay day={row.peak_day} />}
                                    </div>
                                </div>
                            ))
                        )}
                    </Section>

                    <Section title="Confidence levels">
                        <p className="mb-2 text-sm">
                            Renaming a level renames it on every pick. Levels with picks can't be deleted.
                        </p>
                        {confidenceLevels.map((level) => (
                            <LevelForm key={level.id} level={level} />
                        ))}
                        <LevelForm />
                    </Section>

                    <Section title="Glory and shame tags">
                        <p className="mb-2 text-sm">
                            Tags are achievements and don't change a score: a pick scores its best gain since Jan 1.
                            Glory counts a stock's highest price; shame counts its lowest close. A tier at +100% or more
                            counts only after you confirm the double.
                        </p>
                        {tiers.map((tier) => (
                            <TierForm key={tier.id} tier={tier} />
                        ))}
                        <TierForm />
                    </Section>

                    <Section title="Stocks">
                        <p className="mb-2 text-sm">
                            If a day's prices look wrong, such as a split the data hasn't caught up with, remove the
                            day. Re-run it later with <code>laravel aura:update --date YYYY-MM-DD</code>.
                        </p>
                        <div className="space-y-2">
                            {stocks.map((row) => (
                                <div key={row.stock.id} className="rounded border border-[#a88a52] p-2">
                                    <div className="flex flex-wrap justify-between gap-2">
                                        <span className="font-bold">
                                            ${row.stock.ticker}{' '}
                                            <span className="font-normal opacity-75">{row.stock.name}</span>
                                        </span>
                                        <span className="font-['VT323'] text-lg">
                                            ${row.stock.start_price.toFixed(2)} → ${row.stock.latest_price.toFixed(2)} (
                                            {percent(row.stock.latest_gain)}) · peak {percent(row.stock.peak_gain)} ·
                                            low {percent(row.stock.lowest_close_gain)}
                                        </span>
                                    </div>
                                    {row.peak_day && (
                                        <div className="flex flex-wrap items-center justify-between gap-2">
                                            <DayLine day={row.peak_day} label="Peak day" />
                                            <RemoveDay day={row.peak_day} />
                                        </div>
                                    )}
                                    {row.lowest_day && row.lowest_day.id !== row.peak_day?.id && (
                                        <div className="flex flex-wrap items-center justify-between gap-2">
                                            <DayLine day={row.lowest_day} label="Lowest day" />
                                            <RemoveDay day={row.lowest_day} />
                                        </div>
                                    )}
                                </div>
                            ))}
                        </div>
                    </Section>
                </div>
            </main>
        </>
    );
}

function Section({ title, children }: { title: string; children: React.ReactNode }) {
    return (
        <section className="stone-frame">
            <div className="parchment p-4">
                <h2 className="mb-2 text-xl font-bold">{title}</h2>
                {children}
            </div>
        </section>
    );
}

function DayLine({ day, label }: { day: Day; label: string }) {
    return (
        <div className="font-['VT323'] text-lg">
            {label} {day.traded_on}: high ${day.high.toFixed(2)}, close ${day.close.toFixed(2)}, against a start of $
            {day.start_price.toFixed(2)}
        </div>
    );
}

function RemoveDay({ day }: { day: Day }) {
    return (
        <button
            type="button"
            className="btn-small bg-[#8a2d22] text-white"
            onClick={() => {
                if (confirm(`Remove ${day.traded_on}? The stock's score and tags are recalculated without it.`)) {
                    router.delete(`/admin/stock-days/${day.id}`);
                }
            }}
        >
            Remove day
        </button>
    );
}

function LevelForm({ level }: { level?: Level }) {
    const form = useForm({ percent: level?.percent ?? 0, title: level?.title ?? '' });

    function submit(event: FormEvent) {
        event.preventDefault();
        if (level) {
            form.put(`/admin/confidence-levels/${level.id}`, { preserveScroll: true });
        } else {
            form.post('/admin/confidence-levels', { preserveScroll: true, onSuccess: () => form.reset() });
        }
    }

    return (
        <form onSubmit={submit} className="mb-2 flex flex-wrap items-start gap-2">
            <input
                type="number"
                min={1}
                max={100}
                value={form.data.percent || ''}
                placeholder="%"
                onChange={(event) => form.setData('percent', Number(event.target.value))}
                className="field w-20 !text-lg"
                aria-label="Percent"
            />
            <input
                value={form.data.title}
                placeholder="Title, such as Diamond Hands"
                onChange={(event) => form.setData('title', event.target.value)}
                className="field min-w-0 flex-1 !text-lg !normal-case !tracking-normal"
                aria-label="Title"
            />
            <button type="submit" className="btn-small bg-[#6f5330] text-white" disabled={form.processing}>
                {level ? 'Save' : 'Add level'}
            </button>
            {level && (
                <button
                    type="button"
                    className="btn-small bg-[#8a2d22] text-white disabled:opacity-50"
                    disabled={level.picks_count > 0}
                    title={level.picks_count > 0 ? `${level.picks_count} picks use this level` : undefined}
                    onClick={() => router.delete(`/admin/confidence-levels/${level.id}`, { preserveScroll: true })}
                >
                    Delete
                </button>
            )}
            <Errors errors={form.errors} />
        </form>
    );
}

function TierForm({ tier }: { tier?: Tier }) {
    const form = useForm({
        kind: tier?.kind ?? 'glory',
        threshold: tier?.threshold ?? 0,
        name: tier?.name ?? '',
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        if (tier) {
            form.put(`/admin/aura-tiers/${tier.id}`, { preserveScroll: true });
        } else {
            form.post('/admin/aura-tiers', { preserveScroll: true, onSuccess: () => form.reset() });
        }
    }

    return (
        <form onSubmit={submit} className="mb-2 flex flex-wrap items-start gap-2">
            <select
                value={form.data.kind}
                onChange={(event) => form.setData('kind', event.target.value as Tier['kind'])}
                className="field w-28 !text-lg !normal-case"
                aria-label="Kind"
            >
                <option value="glory">Glory</option>
                <option value="shame">Shame</option>
            </select>
            <input
                type="number"
                value={form.data.threshold || ''}
                placeholder="±%"
                onChange={(event) => form.setData('threshold', Number(event.target.value))}
                className="field w-20 !text-lg"
                aria-label="Threshold percent"
            />
            <input
                value={form.data.name}
                placeholder="Name"
                onChange={(event) => form.setData('name', event.target.value)}
                className="field min-w-0 flex-1 !text-lg !normal-case !tracking-normal"
                aria-label="Name"
            />
            <button type="submit" className="btn-small bg-[#6f5330] text-white" disabled={form.processing}>
                {tier ? 'Save' : 'Add tier'}
            </button>
            {tier && (
                <button
                    type="button"
                    className="btn-small bg-[#8a2d22] text-white"
                    onClick={() => router.delete(`/admin/aura-tiers/${tier.id}`, { preserveScroll: true })}
                >
                    Delete
                </button>
            )}
            <Errors errors={form.errors} />
        </form>
    );
}

function Errors({ errors }: { errors: Record<string, string> }) {
    const messages = Object.values(errors);
    if (messages.length === 0) return null;

    return <p className="w-full text-sm text-[#9b1c1c]">{messages.join(' ')}</p>;
}
