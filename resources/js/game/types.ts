import type { Character } from './fortune';

export interface ConfidenceLevel {
    id: number;
    percent: number;
    title: string;
}

export interface ChamberPick {
    id: number;
    player: string;
    avatar: string | null;
    character: Character;
    ticker: string;
    company: string;
    start_price: number;
    price: number;
    gain: number;
    peak_gain: number;
    lowest_gain: number;
    confidence: ConfidenceLevel;
    glory: string | null;
    shame: string | null;
    /** The pick's best gain since its start price, such as 1.12 for +112%. */
    score: number;
    crowned: boolean;
    awaiting_audit: boolean;
    redemption: boolean;
    reverse_split: boolean;
    /** Another player's pick before the reveal: its ticker, prices and tags are withheld. */
    sealed: boolean;
    /** Entered after the reveal, when everyone's picks could be seen. */
    late: boolean;
    /** The day the pick fell 60% or more below its high, which cost it its score. */
    /** The day the pick doubled, once an admin confirmed it. */
    crowned_on: string | null;
    died_on: string | null;
    /** Only trading days after this New York date count for the pick. */
    entered_on: string;
    mine: boolean;
}

export interface Player {
    name: string;
    avatar: string | null;
    /** The player's picks' scores added together. */
    score: number;
    best_gain: number;
    picks: number;
}

export interface Me {
    name: string;
    avatar: string | null;
    isAdmin: boolean;
}

export interface Entry {
    open: boolean;
    opensAt: string;
    closesAt: string;
    /** When everyone's picks are revealed: the close of the first trading day. */
    revealsAt: string;
    /** Until the start date's close, players may change confidence or dismiss a pick. */
    changesCloseAt: string;
    /** The trading day whose close every pick is measured from, such as 2026-12-31. */
    startDate: string;
    /** A high counts only at a price where at least this many dollars traded at that price or above. */
    creditedDollars: number;
    /** How far below its high a close kills a pick, such as 0.6. */
    deathDrawdown: number;
}
