import { Application, Container, FillGradient, Graphics, Rectangle, Sprite, Texture, TilingSprite } from 'pixi.js';
import { Viewport } from 'pixi-viewport';

import { fallen, fortuneFor, ladder } from './fortune';
import { campBanner, characterView, labelView, loadSprites, type CharacterView } from './sprites';
import type { ChamberPick } from './types';

const WORLD_WIDTH = 2400;
const CHAMBER_HEIGHT = Math.round((WORLD_WIDTH * 941) / 1672);
/** Where the chamber picture's floor ends and its carpet begins, as a share of its height. */
const CARPET_TOP = 0.83;
const CAMP_SCALE = 0.5;
const CAMP_WIDTH = 375;
const CAMP_DEPTH = 360;
const COLUMNS = 6;
const FIRST_ROW = CHAMBER_HEIGHT * 0.7;
/** Where each of a camp's characters stands relative to the camp's centre, for one to three picks. */
const POSTS: [number, number][][] = [
    [[0, 0]],
    [
        [-55, 0],
        [55, 0],
    ],
    [
        [-100, 12],
        [0, -22],
        [100, 12],
    ],
];

export interface Chamber {
    focus(pickId: number): void;
    /** Glides to a player's camp and makes its rug glow for a moment; false when they have no camp. */
    focusCamp(player: string): boolean;
    destroy(): void;
}

interface Camp {
    player: string;
    mine: boolean;
    score: number;
    best: number;
    x: number;
    y: number;
    members: { pick: ChamberPick; x: number; y: number; lifted: boolean }[];
}

interface Placed {
    pick: ChamberPick;
    view: CharacterView;
    lifted: boolean;
}

type Detail = 'far' | 'banners' | 'compact' | 'full';

/** Draws the Biotrades Chamber with a camp per player, which players can pan, pinch and tap. */
export async function createChamber(
    host: HTMLElement,
    picks: ChamberPick[],
    onSelect: (pick: ChamberPick) => void,
    /** How much of the screen's right side the panel covers, in screen pixels. */
    coveredRight: () => number,
): Promise<Chamber> {
    const app = new Application();
    await app.init({
        resizeTo: host,
        background: '#140d0a',
        antialias: false,
        resolution: Math.min(window.devicePixelRatio, 2),
        autoDensity: true,
    });
    await loadSprites();
    host.replaceChildren(app.canvas);

    const camps = arrange(picks);
    const lastRow = Math.max(FIRST_ROW, ...camps.map((camp) => camp.y));
    const floorEnd = Math.max(CHAMBER_HEIGHT * CARPET_TOP, lastRow + 150);
    const worldHeight = floorEnd + CHAMBER_HEIGHT * (1 - CARPET_TOP);

    const viewport = new Viewport({
        screenWidth: host.clientWidth,
        screenHeight: host.clientHeight,
        worldWidth: WORLD_WIDTH,
        worldHeight,
        events: app.renderer.events,
    });
    viewport.drag().pinch().wheel({ smooth: 4 }).decelerate({ friction: 0.92 });
    app.stage.addChild(viewport);
    viewport.addChild(hall(floorEnd));

    const rugs = new Container();
    const crowd = new Container();
    const banners = new Container();
    const labels = new Container();
    viewport.addChild(rugs, crowd, banners, labels);

    const placed: Placed[] = [];
    for (const camp of camps) {
        rugs.addChild(rug(camp));
        for (const { pick, x, y, lifted } of camp.members) {
            const fortune = pick.died_on ? fallen : pick.crowned ? ladder[ladder.length - 1] : fortuneFor(pick.gain);
            const view = characterView(pick.character, fortune);
            view.position.set(x, y);
            view.scale.set(CAMP_SCALE);
            view.eventMode = 'static';
            view.cursor = 'pointer';
            view.on('pointertap', () => onSelect(pick));
            placed.push({ pick, view, lifted });
        }
    }
    placed.sort((a, b) => a.view.y - b.view.y).forEach(({ view }) => crowd.addChild(view));

    // The panel covers the right of the screen on desktop, so the hall fits and centres in the space left
    // of it, and the hall's right edge can be panned out from under it.
    const visibleWidth = () => host.clientWidth - coveredRight();
    const fitWidth = () => visibleWidth() / WORLD_WIDTH;
    const clampZoom = () =>
        viewport.clampZoom({ minScale: Math.min(fitWidth(), host.clientHeight / worldHeight), maxScale: 2.5 });
    const clampPan = () =>
        viewport.clamp({
            left: 0,
            top: 0,
            right: WORLD_WIDTH + coveredRight() / viewport.scale.x,
            bottom: worldHeight,
            underflow: 'center',
        });
    clampZoom();
    const phone = host.clientWidth < 768;
    viewport.setZoom(phone ? Math.max(fitWidth(), 0.34) : fitWidth(), true);
    clampPan();
    viewport.moveCorner(WORLD_WIDTH / 2 - visibleWidth() / 2 / viewport.scale.x, 0);
    viewport.on('zoomed', clampPan);

    /** Glides so a point of the hall lands in the middle of the part of the screen the panel leaves visible. */
    const glideTo = (x: number, y: number, scale: number, time: number) =>
        viewport.animate({
            position: { x: x + coveredRight() / 2 / scale, y },
            scale,
            time,
            ease: 'easeInOutSine',
        });

    let detail: Detail | undefined;
    const drawLabels = () => {
        const zoom = viewport.scale.x;
        const next: Detail = zoom < 0.3 ? 'far' : zoom < 0.55 ? 'banners' : zoom < 1 ? 'compact' : 'full';
        if (next !== detail) {
            detail = next;
            for (const layer of [banners, labels]) {
                layer.removeChildren().forEach((child) => child.destroy({ children: true }));
            }

            for (const camp of camps) {
                if (detail === 'far' && !camp.mine) continue;
                const banner = campBanner(camp.player, camp.score, {
                    compact: detail === 'far' || detail === 'banners',
                    highlight: camp.mine,
                });
                banner.position.set(camp.x, camp.y + 62);
                banners.addChild(banner);
            }

            if (detail === 'compact' || detail === 'full') {
                for (const { pick, view, lifted } of placed) {
                    const tag = labelView(
                        {
                            ticker: pick.ticker,
                            price: pick.sealed ? '' : `$${pick.price.toFixed(2)}`,
                            change: pick.sealed
                                ? 'sealed'
                                : `${pick.died_on ? 'RIP ' : ''}${pick.gain >= 0 ? '+' : ''}${(pick.gain * 100).toFixed(1)}%`,
                            positive: pick.gain >= 0 && !pick.died_on,
                        },
                        { compact: detail === 'compact', highlight: pick.mine },
                    );
                    tag.position.set(view.x, view.y + view.top * CAMP_SCALE);
                    if (lifted) tag.pivot.y += tag.getLocalBounds().height + 2;
                    tag.eventMode = 'static';
                    tag.cursor = 'pointer';
                    tag.on('pointertap', () => onSelect(pick));
                    labels.addChild(tag);
                }
            }
        }
        for (const layer of [banners, labels]) {
            for (const child of layer.children) child.scale.set(0.85 / zoom);
        }
    };
    drawLabels();
    viewport.on('zoomed', drawLabels);

    const onResize = () => {
        viewport.resize(host.clientWidth, host.clientHeight, WORLD_WIDTH, worldHeight);
        clampZoom();
        clampPan();
        drawLabels();
    };
    const observer = new ResizeObserver(onResize);
    observer.observe(host);

    const glow = new Graphics();
    glow.visible = false;
    rugs.addChild(glow);
    let glowLeft = 0;

    app.ticker.add((ticker) => {
        placed.forEach(({ view }) => view.animate(ticker));
        if (glowLeft > 0) {
            glowLeft -= ticker.deltaMS;
            glow.alpha = Math.max(0, Math.min(1, glowLeft / 600)) * (0.65 + 0.35 * Math.sin(glowLeft / 90));
            glow.visible = glowLeft > 0;
        }
    });

    return {
        focus(pickId) {
            const target = placed.find(({ pick }) => pick.id === pickId);
            if (!target) return;
            glideTo(target.view.x, target.view.y - 90 * CAMP_SCALE, Math.max(viewport.scale.x, 1.1), 600);
        },
        focusCamp(player) {
            const camp = camps.find((candidate) => candidate.player === player);
            if (!camp) return false;
            glideTo(camp.x, camp.y - 70, Math.max(viewport.scale.x, phone ? 0.8 : 0.9), 700);
            glow.clear()
                .ellipse(camp.x, camp.y + 8, 180, 56)
                .fill({ color: 0xfff1a8, alpha: 0.25 })
                .stroke({ color: 0xfff1a8, width: 6 });
            glowLeft = 3000;
            return true;
        },
        destroy() {
            observer.disconnect();
            app.destroy(true, { children: true });
        },
    };
}

/**
 * Gives each player a camp, ranked by their picks' scores added together, so the best camps stand by the quest board,
 * in staggered rows that run on down the hall as more players join.
 */
function arrange(picks: ChamberPick[]): Camp[] {
    const byPlayer = new Map<string, ChamberPick[]>();
    for (const pick of picks) {
        byPlayer.set(pick.player, [...(byPlayer.get(pick.player) ?? []), pick]);
    }

    const ranked = [...byPlayer.entries()]
        .map(([player, own]) => ({
            player,
            own: own.sort((a, b) => b.gain - a.gain || a.id - b.id),
            score: own.reduce((sum, pick) => sum + pick.score, 0),
            best: Math.max(...own.map((pick) => pick.gain)),
            firstDouble: own.map((pick) => pick.crowned_on ?? '9999').sort()[0],
        }))
        .sort(
            (a, b) =>
                b.score - a.score ||
                a.firstDouble.localeCompare(b.firstDouble) ||
                b.best - a.best ||
                a.player.localeCompare(b.player),
        );

    const left = (WORLD_WIDTH - COLUMNS * CAMP_WIDTH) / 2;
    return ranked.map(({ player, own, score, best }, index) => {
        const row = Math.floor(index / COLUMNS);
        const inRow = Math.min(COLUMNS, ranked.length - row * COLUMNS);
        const column = (index % COLUMNS) + (COLUMNS - inRow) / 2;
        const x = left + CAMP_WIDTH * (column + 0.5) + (row % 2 ? 30 : -30);
        const y = FIRST_ROW + row * CAMP_DEPTH;
        const shown = own.slice(0, 3);
        const posts = POSTS[shown.length - 1];
        // The best pick stands in the middle, a step back.
        const seats = shown.length === 3 ? [shown[1], shown[0], shown[2]] : shown;

        return {
            player,
            mine: own.some((pick) => pick.mine),
            score,
            best,
            x,
            y,
            members: seats.map((pick, seat) => ({
                pick,
                x: x + posts[seat][0],
                y: y + posts[seat][1],
                lifted: seat % 2 === 1,
            })),
        };
    });
}

/** The chamber picture, its floor continued down the hall as far as the camps need, and its carpet at the end. */
function hall(floorEnd: number): Container {
    const hall = new Container();
    const picture = Texture.from('chamber');
    const { width, height } = picture.source;
    const zoom = WORLD_WIDTH / width;
    const cut = Math.round(height * CARPET_TOP);

    const top = new Sprite(new Texture({ source: picture.source, frame: new Rectangle(0, 0, width, cut) }));
    top.scale.set(zoom);
    const carpet = new Sprite(
        new Texture({ source: picture.source, frame: new Rectangle(0, cut, width, height - cut) }),
    );
    carpet.scale.set(zoom);
    carpet.y = floorEnd;

    const seam = cut * zoom;
    const extra = floorEnd - seam;
    hall.addChild(top, carpet);
    if (extra > 0) {
        // The repeated floor starts a little above the picture's own floor ends and fades in over it.
        const blend = 260;
        const floorTexture = Texture.from('floor');
        const floor = new TilingSprite({ texture: floorTexture, width: WORLD_WIDTH, height: extra });
        floor.tileScale.set(0.55);
        floor.y = seam;
        const edge = new TilingSprite({ texture: floorTexture, width: WORLD_WIDTH, height: blend });
        edge.tileScale.set(0.55);
        edge.y = seam - blend;
        // Line the band's tiles up with the floor below it.
        edge.tilePosition.y = blend;
        edge.mask = fadeIn(edge.y, blend);

        const shade = (from: { x: number; y: number }, to: { x: number; y: number }, alpha: number) =>
            new FillGradient({
                type: 'linear',
                start: from,
                end: to,
                textureSpace: 'local',
                colorStops: [
                    { offset: 0, color: `rgba(20, 13, 10, ${alpha})` },
                    { offset: 1, color: 'rgba(20, 13, 10, 0)' },
                ],
            });
        const walls = new Graphics()
            .rect(0, seam, 220, extra)
            .fill(shade({ x: 0, y: 0 }, { x: 1, y: 0 }, 0.8))
            .rect(WORLD_WIDTH - 220, seam, 220, extra)
            .fill(shade({ x: 1, y: 0 }, { x: 0, y: 0 }, 0.8))
            .rect(0, floorEnd - 120, WORLD_WIDTH, 120)
            .fill(shade({ x: 0, y: 1 }, { x: 0, y: 0 }, 0.35));
        hall.addChild(floor, edge, edge.mask as Sprite, walls);
    }

    return hall;
}

/** A mask that is clear at the top and fades to solid at the bottom. */
function fadeIn(y: number, height: number): Sprite {
    const canvas = document.createElement('canvas');
    canvas.width = 1;
    canvas.height = 256;
    const context = canvas.getContext('2d')!;
    const gradient = context.createLinearGradient(0, 0, 0, canvas.height);
    gradient.addColorStop(0, 'rgba(255, 255, 255, 0)');
    gradient.addColorStop(1, 'rgba(255, 255, 255, 1)');
    context.fillStyle = gradient;
    context.fillRect(0, 0, 1, canvas.height);

    const mask = new Sprite(Texture.from(canvas));
    mask.position.set(0, y);
    mask.width = WORLD_WIDTH;
    mask.height = height;
    return mask;
}

/** The patch of floor a camp stands on: gold-trimmed for a camp in profit, mossy grey for one in the red. */
function rug(camp: Camp): Graphics {
    const color = camp.score < 0 ? 0x4a5a4a : camp.best >= 0.4 ? 0xd9a441 : 0x8a5a3a;
    return new Graphics()
        .ellipse(camp.x, camp.y + 8, 165, 48)
        .fill({ color, alpha: 0.22 })
        .stroke({ color, width: 3, alpha: camp.mine ? 0.9 : 0.45 });
}
