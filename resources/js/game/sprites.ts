import { Assets, ColorMatrixFilter, Container, Graphics, Sprite, Text, Texture, type Ticker } from 'pixi.js';

import { characters, fallen, ladder, type Character, type Fortune, type Look, type Prop } from './fortune';

const looks: Look[] = [...new Set([...ladder, fallen].map((fortune) => fortune.look))];
const props: Prop[] = [
    ...new Set(
        ladder.flatMap((fortune) =>
            [fortune.platform, fortune.behind, fortune.companion, fortune.overhead, ...fortune.floor].filter(
                (prop): prop is Prop => prop !== undefined,
            ),
        ),
    ),
    'laurel',
    'sparkle',
];

export async function loadSprites(): Promise<void> {
    await Promise.all([document.fonts.load('20px VT323'), document.fonts.load('20px "Pixelify Sans"')]);
    await Assets.load([
        { alias: 'chamber', src: '/game/chamber.jpg' },
        { alias: 'floor', src: '/game/floor.jpg' },
        ...characters.flatMap((character) =>
            looks.map((look) => ({ alias: `${character}_${look}`, src: `/game/characters/${character}_${look}.png` })),
        ),
        ...props.map((prop) => ({ alias: prop, src: `/game/props/${prop}.png` })),
    ]);
}

export interface Label {
    name?: string;
    ticker: string;
    price: string;
    change: string;
    positive: boolean;
}

export interface CharacterView extends Container {
    /** Where the top of the character, or of the cloud above it, is, relative to its feet. */
    top: number;
    animate(ticker: Ticker): void;
}

const CHARACTER_HEIGHT = 200;

/** One pick's character standing in the chamber, dressed for its fortune, with its label above its head. */
export function characterView(character: Character, fortune: Fortune, label?: Label): CharacterView {
    const view = new Container() as CharacterView;
    const body = Sprite.from(`${character}_${fortune.look}`);
    body.anchor.set(0.5, 1);

    const platform = fortune.platform ? propSprite(fortune.platform, 130) : undefined;
    const standHeight = platform ? platform.height * 0.82 : 0;
    const top = -standHeight - Math.max(CHARACTER_HEIGHT, body.height);
    const time = Math.random() * 10;

    if (fortune.aura > 0) {
        view.addChild(auraSprite(fortune.aura, top));
    }

    if (fortune.behind) {
        const behind = propSprite(fortune.behind, 105);
        behind.position.set(-28, -4);
        behind.alpha = 0.95;
        view.addChild(behind);
    }

    if (fortune.halo) {
        const halo = propSprite('laurel', 92);
        halo.anchor.set(0.5, 0.5);
        halo.position.set(0, top + 38);
        halo.alpha = 0.9;
        view.addChild(halo);
    }

    if (platform) {
        view.addChild(platform);
    }

    body.position.set(0, -standHeight);
    body.filters = fortuneFilters(fortune);
    body.alpha = fortune.ghost > 0 ? fortune.ghost : 1;
    view.addChild(body);

    const flies: { sprite: Sprite; x: number; y: number }[] = [];

    fortune.floor.forEach((prop, index) => {
        const sprite = propSprite(prop, prop === 'puddle' ? 120 : prop === 'chest' ? 70 : 48);
        const slots = [
            [-70, 2],
            [68, 2],
            [-100, 6],
        ];
        const [x, y] = prop === 'puddle' ? [0, 10] : (slots[index] ?? [0, 0]);
        sprite.position.set(x, prop === 'flies' ? top + CHARACTER_HEIGHT * 0.45 : y);
        if (prop === 'flies') {
            flies.push({ sprite, x: sprite.x, y: sprite.y });
        }
        if (prop === 'puddle') {
            sprite.alpha = 0.85;
            view.addChildAt(sprite, view.getChildIndex(platform ?? body));
        } else {
            view.addChild(sprite);
        }
    });

    if (fortune.companion) {
        const companion = propSprite(fortune.companion, 40);
        companion.position.set(48, 4);
        view.addChild(companion);
    }

    const sparkles = Array.from({ length: fortune.sparkles }, (_, index) => {
        const sparkle = propSprite('sparkle', 22);
        sparkle.anchor.set(0.5);
        const spots = [
            [-46, 0.35],
            [44, 0.55],
            [-34, 0.8],
            [40, 0.15],
            [0, -0.08],
        ];
        const [x, along] = spots[index];
        sparkle.position.set(x, top + CHARACTER_HEIGHT * along);
        view.addChild(sparkle);
        return sparkle;
    });

    const overhead = fortune.overhead ? propSprite(fortune.overhead, 96) : undefined;
    if (overhead) {
        overhead.anchor.set(0.5, 1);
        overhead.position.set(0, top - 6);
        view.addChild(overhead);
    }

    view.top = top - (overhead ? overhead.height + 12 : 14);

    if (label) {
        const tag = labelView(label);
        tag.position.set(0, view.top);
        view.addChild(tag);
    }

    view.animate = (ticker) => {
        const t = time + ticker.lastTime / 1000;
        const sway = fortune.step < 0 ? 0.6 : 1;
        body.scale.set(1, 1 + Math.sin(t * 2.2 * sway) * 0.012);
        if (fortune.ghost > 0) {
            body.position.y = -standHeight - 6 - Math.sin(t * 1.6) * 4;
        }
        sparkles.forEach((sparkle, index) => {
            const pulse = (Math.sin(t * 3 + index * 1.7) + 1) / 2;
            sparkle.alpha = 0.25 + pulse * 0.75;
            sparkle.scale.set((0.6 + pulse * 0.5) * (22 / sparkle.texture.width));
        });
        flies.forEach((fly, index) => {
            fly.sprite.position.set(fly.x + Math.sin(t * 5 + index) * 6, fly.y + Math.cos(t * 7 + index) * 4);
        });
        if (overhead) {
            overhead.y = top - 6 + Math.sin(t * 1.2) * 3;
        }
    };

    return view;
}

function propSprite(prop: Prop, width: number): Sprite {
    const sprite = Sprite.from(prop);
    sprite.anchor.set(0.5, 1);
    sprite.scale.set(width / sprite.texture.width);
    return sprite;
}

let auraTexture: Texture | undefined;

function auraSprite(strength: number, top: number): Sprite {
    auraTexture ??= radialTexture();
    const aura = new Sprite(auraTexture);
    aura.anchor.set(0.5);
    aura.position.set(0, top + CHARACTER_HEIGHT * 0.5);
    aura.width = 150 + strength * 90;
    aura.height = CHARACTER_HEIGHT * (1.05 + strength * 0.35);
    aura.alpha = 0.25 + strength * 0.6;
    aura.blendMode = 'add';
    return aura;
}

function radialTexture(): Texture {
    const canvas = document.createElement('canvas');
    canvas.width = canvas.height = 128;
    const context = canvas.getContext('2d')!;
    const gradient = context.createRadialGradient(64, 64, 4, 64, 64, 64);
    gradient.addColorStop(0, 'rgba(255, 226, 120, 0.9)');
    gradient.addColorStop(0.45, 'rgba(255, 196, 60, 0.35)');
    gradient.addColorStop(1, 'rgba(255, 180, 40, 0)');
    context.fillStyle = gradient;
    context.fillRect(0, 0, 128, 128);
    return Texture.from(canvas);
}

/** Desaturation, grime, gold and ghostly blue as one color matrix... */
function fortuneFilters(fortune: Fortune): ColorMatrixFilter[] {
    if (!fortune.desaturate && !fortune.grime && !fortune.gold && !fortune.ghost) {
        return [];
    }

    const d = fortune.desaturate;
    const keep = 1 - d;
    const [lr, lg, lb] = [0.299 * d, 0.587 * d, 0.114 * d];
    const dim = 1 - fortune.grime * 0.35;
    const warm = [1 + fortune.gold * 0.25, 1 + fortune.gold * 0.12, 1 - fortune.gold * 0.25];
    const cold = fortune.ghost > 0 ? [0.75, 0.9, 1.25] : [1, 1, 1];
    const grimeTint = [1, 1 - fortune.grime * 0.08, 1 - fortune.grime * 0.2];
    const scale = [0, 1, 2].map((channel) => dim * warm[channel] * cold[channel] * grimeTint[channel]);

    const filter = new ColorMatrixFilter();
    filter.matrix = [
        (keep + lr) * scale[0],
        lg * scale[0],
        lb * scale[0],
        0,
        0,
        lr * scale[1],
        (keep + lg) * scale[1],
        lb * scale[1],
        0,
        0,
        lr * scale[2],
        lg * scale[2],
        (keep + lb) * scale[2],
        0,
        0,
        0,
        0,
        0,
        1,
        0,
    ];
    return [filter];
}

/** The tag floating above a character: name if given, ticker and price, and change; compact shows only ticker and change. */
export function labelView(label: Label, options: { compact?: boolean; highlight?: boolean } = {}): Container {
    const tag = new Container();
    const style = { fontFamily: 'VT323, monospace', fill: '#f8ecd0', fontSize: 19 } as const;
    const changeStyle = { ...style, fill: label.positive ? '#7ee081' : '#ff7b6b' };
    const lines = options.compact
        ? [new Text({ text: `$${label.ticker} ${label.change}`, style: changeStyle, resolution: 2 })]
        : [
              ...(label.name
                  ? [new Text({ text: label.name, style: { ...style, fontSize: 20, fill: '#ffe7a8' }, resolution: 2 })]
                  : []),
              new Text({ text: `$${label.ticker}  ${label.price}`, style, resolution: 2 }),
              new Text({ text: label.change, style: changeStyle, resolution: 2 }),
          ];

    const width = Math.max(...lines.map((line) => line.width)) + 18;
    let y = 6;
    for (const line of lines) {
        line.anchor.set(0.5, 0);
        line.position.set(0, y);
        y += line.height - 3;
    }
    const height = y + 5;

    const box = new Graphics()
        .roundRect(-width / 2, 0, width, height, 6)
        .fill({ color: 0x1b120e, alpha: 0.82 })
        .stroke({ color: options.highlight ? 0x9dff8a : 0xc9a25a, width: options.highlight ? 2.5 : 1.5, alpha: 0.9 })
        .poly([-6, height, 6, height, 0, height + 7])
        .fill({ color: 0x1b120e, alpha: 0.82 });

    tag.addChild(box, ...lines);
    tag.pivot.set(0, height + 7);
    return tag;
}

/** The pennant in front of a player's camp: their name, and their total score unless compact. */
export function campBanner(
    name: string,
    score: number,
    options: { compact?: boolean; highlight?: boolean } = {},
): Container {
    const banner = new Container();
    const text = new Text({
        text: options.compact ? name : `${name}  ${score >= 0 ? '+' : ''}${Math.round(score * 100)}%`,
        style: { fontFamily: '"Pixelify Sans", sans-serif', fontSize: 17, fill: '#2b1a0e' },
        resolution: 2,
    });
    text.anchor.set(0.5, 0.5);

    const width = text.width + 22;
    const height = text.height + 8;
    const border = options.highlight ? 0x3f9b3a : score < 0 ? 0x6b3a3a : 0x8a6326;
    const body = new Graphics()
        .poly([
            -width / 2 - 8,
            0,
            -width / 2,
            -height / 2,
            width / 2,
            -height / 2,
            width / 2 + 8,
            0,
            width / 2,
            height / 2,
            -width / 2,
            height / 2,
        ])
        .fill({ color: score < 0 ? 0xcdbfa8 : 0xf1dfb4 })
        .stroke({ color: border, width: options.highlight ? 3 : 2 });

    banner.addChild(body, text);
    return banner;
}
