// src/public/game.ts
import * as PIXI from 'pixi.js';

const app = new PIXI.Application({ width: 800, height: 600 });
document.body.appendChild(app.view as unknown as HTMLCanvasElement);

// The rest of your PixiJS game code goes here
