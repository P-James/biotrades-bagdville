import { Head } from '@inertiajs/react';
import { Application, Container, Graphics, Text } from 'pixi.js';
import { useEffect, useRef, useState } from 'react';

import { characterNames, characters, ladder, type Character } from '../game/fortune';
import { characterView, loadSprites, type CharacterView } from '../game/sprites';

const COLUMNS = 8;
const CELL_WIDTH = 230;
const CELL_HEIGHT = 470;

export default function FortuneLadder() {
    const host = useRef<HTMLDivElement>(null);
    const [character, setCharacter] = useState<Character>('male');

    useEffect(() => {
        const app = new Application();
        let cancelled = false;

        void (async () => {
            const rows = Math.ceil(ladder.length / COLUMNS);
            await app.init({
                width: COLUMNS * CELL_WIDTH,
                height: rows * CELL_HEIGHT,
                background: '#2a1f1a',
                antialias: false,
                resolution: window.devicePixelRatio,
                autoDensity: true,
            });
            await loadSprites();
            if (cancelled) {
                app.destroy(true);
                return;
            }
            host.current?.replaceChildren(app.canvas);
            app.canvas.style.width = '100%';
            app.canvas.style.height = 'auto';

            const steps = [...ladder].reverse();
            const views: CharacterView[] = [];
            steps.forEach((fortune, index) => {
                const cell = new Container();
                cell.position.set((index % COLUMNS) * CELL_WIDTH, Math.floor(index / COLUMNS) * CELL_HEIGHT);
                cell.addChild(
                    new Graphics()
                        .rect(4, 4, CELL_WIDTH - 8, CELL_HEIGHT - 8)
                        .fill({ color: fortune.step >= 0 ? 0x3a2c22 : 0x2b2a30 }),
                );
                const caption = new Text({
                    text: `${fortune.step > 0 ? '+' : ''}${fortune.step}%`,
                    style: {
                        fontFamily: 'VT323, monospace',
                        fontSize: 34,
                        fill: fortune.step > 0 ? '#7ee081' : fortune.step < 0 ? '#ff7b6b' : '#f8ecd0',
                    },
                    resolution: 2,
                });
                caption.anchor.set(0.5, 1);
                caption.position.set(CELL_WIDTH / 2, CELL_HEIGHT - 14);
                const view = characterView(character, fortune, {
                    name: characterNames[character],
                    ticker: 'BAGD',
                    price: `$${(10 * (1 + fortune.step / 100)).toFixed(2)}`,
                    change: `${fortune.step >= 0 ? '+' : ''}${fortune.step}%`,
                    positive: fortune.step >= 0,
                });
                view.position.set(CELL_WIDTH / 2, CELL_HEIGHT - 60);
                cell.addChild(view, caption);
                app.stage.addChild(cell);
                views.push(view);
            });

            app.ticker.add((ticker) => views.forEach((view) => view.animate(ticker)));
        })();

        return () => {
            cancelled = true;
            if (app.renderer) {
                app.destroy(true);
            }
        };
    }, [character]);

    return (
        <>
            <Head title="Fortune ladder" />
            <main className="min-h-screen bg-[#1b120e] p-4 font-['Pixelify_Sans'] text-[#f8ecd0]">
                <h1 className="text-2xl font-bold">Fortune ladder</h1>
                <p className="mb-3 text-[#cbb89a]">
                    Every 5% step of a stock's gain since Jan 1, from +100% down to −95%.
                </p>
                <div className="mb-4 flex flex-wrap gap-2">
                    {characters.map((option) => (
                        <button
                            key={option}
                            type="button"
                            onClick={() => setCharacter(option)}
                            className={`rounded border px-3 py-1 ${option === character ? 'border-[#e9c46a] bg-[#4a3424]' : 'border-[#6b5440] bg-[#2a1f1a]'}`}
                        >
                            {characterNames[option]}
                        </button>
                    ))}
                </div>
                <div ref={host} />
            </main>
        </>
    );
}
