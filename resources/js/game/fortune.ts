export type Character = 'male' | 'female' | 'nonbinary' | 'hooded';

export type Look =
    | 'base'
    | 'glow'
    | 'squire'
    | 'chain'
    | 'knight'
    | 'champion'
    | 'legend'
    | 'sweaty'
    | 'ragged'
    | 'wretched'
    | 'dead';

export type Prop =
    | 'coins_few'
    | 'coins_stack'
    | 'coins_heap'
    | 'chest'
    | 'money_bag'
    | 'crate'
    | 'stone_step'
    | 'marble_pedestal'
    | 'golden_dais'
    | 'laurel'
    | 'sparkle'
    | 'mouse'
    | 'golden_mouse'
    | 'rain_cloud'
    | 'storm_cloud'
    | 'flies'
    | 'puddle'
    | 'iou'
    | 'cardboard_box'
    | 'down_sign';

/** How a character looks at one 5% step of its stock's gain since the start price. */
export interface Fortune {
    step: number;
    look: Look;
    platform?: Prop;
    floor: Prop[];
    behind?: Prop;
    companion?: Prop;
    overhead?: Prop;
    halo?: boolean;
    sparkles: number;
    aura: number;
    gold: number;
    grime: number;
    desaturate: number;
    ghost: number;
}

const plain = {
    floor: [],
    sparkles: 0,
    aura: 0,
    gold: 0,
    grime: 0,
    desaturate: 0,
    ghost: 0,
} satisfies Partial<Fortune>;

/** A pick that fell too far from its high: its ghost over a gravestone. */
export const fallen: Fortune = { ...plain, step: -100, look: 'dead' };

export const characters: Character[] = ['male', 'female', 'nonbinary', 'hooded'];

export const characterNames: Record<Character, string> = {
    male: 'Male',
    female: 'Female',
    nonbinary: 'Non-binary',
    hooded: 'Prefer not to say',
};

/** Every 5% step from −95% to +100%, each one a small change from its neighbour. */
export const ladder: Fortune[] = [
    {
        ...plain,
        step: -95,
        look: 'wretched',
        overhead: 'storm_cloud',
        behind: 'cardboard_box',
        floor: ['puddle'],
        desaturate: 0.85,
        ghost: 0.45,
    },
    {
        ...plain,
        step: -90,
        look: 'wretched',
        overhead: 'storm_cloud',
        behind: 'cardboard_box',
        floor: ['puddle'],
        desaturate: 0.75,
        ghost: 0.6,
    },
    {
        ...plain,
        step: -85,
        look: 'wretched',
        overhead: 'storm_cloud',
        behind: 'cardboard_box',
        floor: ['puddle', 'iou'],
        desaturate: 0.65,
        ghost: 0.75,
    },
    {
        ...plain,
        step: -80,
        look: 'wretched',
        overhead: 'storm_cloud',
        behind: 'cardboard_box',
        floor: ['puddle', 'iou', 'flies'],
        grime: 0.5,
        desaturate: 0.55,
        ghost: 0.9,
    },
    {
        ...plain,
        step: -75,
        look: 'wretched',
        overhead: 'storm_cloud',
        behind: 'cardboard_box',
        floor: ['puddle', 'iou', 'flies'],
        grime: 0.5,
        desaturate: 0.5,
    },
    {
        ...plain,
        step: -70,
        look: 'wretched',
        overhead: 'storm_cloud',
        behind: 'down_sign',
        floor: ['puddle', 'flies'],
        grime: 0.45,
        desaturate: 0.45,
    },
    {
        ...plain,
        step: -65,
        look: 'wretched',
        overhead: 'storm_cloud',
        behind: 'cardboard_box',
        floor: ['puddle', 'flies'],
        grime: 0.45,
        desaturate: 0.4,
    },
    {
        ...plain,
        step: -60,
        look: 'wretched',
        overhead: 'rain_cloud',
        behind: 'cardboard_box',
        floor: ['puddle', 'flies'],
        grime: 0.4,
        desaturate: 0.35,
    },
    {
        ...plain,
        step: -55,
        look: 'ragged',
        overhead: 'rain_cloud',
        behind: 'cardboard_box',
        floor: ['puddle', 'flies'],
        grime: 0.4,
        desaturate: 0.3,
    },
    {
        ...plain,
        step: -50,
        look: 'ragged',
        overhead: 'rain_cloud',
        behind: 'down_sign',
        floor: ['puddle', 'iou'],
        grime: 0.35,
        desaturate: 0.25,
    },
    {
        ...plain,
        step: -45,
        look: 'ragged',
        overhead: 'rain_cloud',
        behind: 'down_sign',
        floor: ['puddle'],
        grime: 0.35,
        desaturate: 0.2,
    },
    {
        ...plain,
        step: -40,
        look: 'ragged',
        overhead: 'rain_cloud',
        floor: ['puddle', 'iou', 'flies'],
        grime: 0.3,
        desaturate: 0.15,
    },
    {
        ...plain,
        step: -35,
        look: 'ragged',
        overhead: 'rain_cloud',
        floor: ['puddle', 'flies'],
        grime: 0.3,
        desaturate: 0.1,
    },
    { ...plain, step: -30, look: 'ragged', floor: ['puddle', 'flies'], grime: 0.25, desaturate: 0.1 },
    { ...plain, step: -25, look: 'sweaty', floor: ['puddle', 'iou', 'flies'], grime: 0.2, desaturate: 0.05 },
    { ...plain, step: -20, look: 'sweaty', floor: ['iou', 'flies'], grime: 0.15, desaturate: 0.05 },
    { ...plain, step: -15, look: 'sweaty', floor: ['iou'], grime: 0.1 },
    { ...plain, step: -10, look: 'sweaty', grime: 0.05 },
    { ...plain, step: -5, look: 'base', floor: ['iou'], grime: 0.05 },
    { ...plain, step: 0, look: 'base' },
    { ...plain, step: 5, look: 'base', floor: ['coins_few'] },
    { ...plain, step: 10, look: 'glow', floor: ['coins_few'] },
    { ...plain, step: 15, look: 'glow', floor: ['coins_stack'] },
    { ...plain, step: 20, look: 'squire', floor: ['coins_stack'] },
    { ...plain, step: 25, look: 'squire', platform: 'crate', floor: ['coins_stack'] },
    { ...plain, step: 30, look: 'squire', platform: 'crate', floor: ['coins_heap'] },
    { ...plain, step: 35, look: 'chain', platform: 'crate', floor: ['coins_heap'] },
    { ...plain, step: 40, look: 'chain', platform: 'crate', floor: ['coins_heap'], aura: 0.2 },
    { ...plain, step: 45, look: 'chain', platform: 'stone_step', floor: ['coins_heap', 'money_bag'], aura: 0.25 },
    {
        ...plain,
        step: 50,
        look: 'chain',
        platform: 'stone_step',
        floor: ['coins_heap', 'money_bag'],
        sparkles: 1,
        aura: 0.3,
    },
    {
        ...plain,
        step: 55,
        look: 'knight',
        platform: 'stone_step',
        floor: ['coins_heap', 'money_bag'],
        sparkles: 1,
        aura: 0.35,
    },
    {
        ...plain,
        step: 60,
        look: 'knight',
        platform: 'stone_step',
        floor: ['chest'],
        companion: 'mouse',
        sparkles: 1,
        aura: 0.4,
    },
    {
        ...plain,
        step: 65,
        look: 'knight',
        platform: 'marble_pedestal',
        floor: ['chest'],
        companion: 'mouse',
        sparkles: 2,
        aura: 0.45,
    },
    {
        ...plain,
        step: 70,
        look: 'knight',
        platform: 'marble_pedestal',
        floor: ['chest', 'money_bag'],
        companion: 'mouse',
        sparkles: 2,
        aura: 0.5,
    },
    {
        ...plain,
        step: 75,
        look: 'champion',
        platform: 'marble_pedestal',
        floor: ['chest', 'money_bag'],
        companion: 'mouse',
        sparkles: 2,
        aura: 0.55,
    },
    {
        ...plain,
        step: 80,
        look: 'champion',
        platform: 'marble_pedestal',
        floor: ['chest', 'money_bag'],
        companion: 'mouse',
        sparkles: 3,
        aura: 0.6,
    },
    {
        ...plain,
        step: 85,
        look: 'champion',
        platform: 'golden_dais',
        floor: ['chest', 'money_bag'],
        companion: 'mouse',
        halo: true,
        sparkles: 3,
        aura: 0.7,
    },
    {
        ...plain,
        step: 90,
        look: 'champion',
        platform: 'golden_dais',
        floor: ['chest', 'money_bag'],
        companion: 'golden_mouse',
        halo: true,
        sparkles: 4,
        aura: 0.8,
        gold: 0.1,
    },
    {
        ...plain,
        step: 95,
        look: 'champion',
        platform: 'golden_dais',
        floor: ['chest', 'money_bag', 'coins_heap'],
        companion: 'golden_mouse',
        halo: true,
        sparkles: 4,
        aura: 0.9,
        gold: 0.2,
    },
    {
        ...plain,
        step: 100,
        look: 'legend',
        platform: 'golden_dais',
        floor: ['chest', 'money_bag', 'coins_heap'],
        companion: 'golden_mouse',
        halo: true,
        sparkles: 5,
        aura: 1,
    },
];

/** The ladder step for a gain, such as 0.37 for +37%, rounded toward zero to the nearest 5%. */
export function fortuneFor(gain: number): Fortune {
    const percent = Math.trunc((gain * 100) / 5) * 5;
    const step = Math.max(-95, Math.min(100, percent));

    return ladder.find((fortune) => fortune.step === step) ?? ladder[19];
}
