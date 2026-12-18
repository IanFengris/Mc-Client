/** Still pictures of skins and capes for the cards. */
import { SkinViewer } from 'skinview3d';
import type { SkinVariant } from '../../lib/types';

const CARD_WIDTH = 150;
const CARD_HEIGHT = 200;

export const modelOf = (variant: SkinVariant) => (variant === 'slim' ? 'slim' : 'default');

function loadImage(source: string): Promise<HTMLImageElement> {
  return new Promise((resolve, reject) => {
    const image = new Image();
    image.onload = () => resolve(image);
    image.onerror = () => reject(new Error('unreadable image'));
    image.src = source;
  });
}

/** Cuts areas of a texture onto a small canvas, scaled up without blur. */
async function cut(source: string, width: number, height: number, areas: number[][]) {
  const image = await loadImage(source);
  const canvas = document.createElement('canvas');
  const scale = 8;
  [canvas.width, canvas.height] = [width * scale, height * scale];
  const context = canvas.getContext('2d')!;
  context.imageSmoothingEnabled = false;
  for (const [x, y] of areas) {
    context.drawImage(image, x, y, width, height, 0, 0, canvas.width, canvas.height);
  }
  return canvas.toDataURL();
}

/** The face with its hat layer: the fallback when 3D drawing is not available. */
export const face = (skin: string) =>
  cut(skin, 8, 8, [
    [8, 8],
    [40, 8],
  ]);

/** The side of a cape that others see. */
export const capeFront = (cape: string) => cut(cape, 10, 16, [[1, 1]]);

/** Which arm width the pixels suggest, for skins that do not say. */
export async function detectVariant(skin: string): Promise<SkinVariant> {
  const viewer = new SkinViewer({ renderPaused: true });
  try {
    await viewer.loadSkin(skin, { model: 'auto-detect' });
    return viewer.playerObject.skin.modelType === 'slim' ? 'slim' : 'classic';
  } finally {
    viewer.dispose();
    // dispose() keeps the WebGL context, and the browser only allows a few.
    viewer.renderer.forceContextLoss();
  }
}

const pictures = new Map<string, Promise<string>>();
let camera: SkinViewer | undefined;
// One viewer draws all cards, so the pictures are made one after another.
let queue: Promise<unknown> = Promise.resolve();

async function photograph(skin: string, variant: SkinVariant) {
  camera ??= new SkinViewer({
    width: CARD_WIDTH,
    height: CARD_HEIGHT,
    renderPaused: true,
    preserveDrawingBuffer: true,
  });
  await camera.loadSkin(skin, { model: modelOf(variant) });
  camera.render();
  return camera.canvas.toDataURL();
}

/** A front view of the whole player, kept in memory. */
export function skinPicture(id: string, skin: string, variant: SkinVariant): Promise<string> {
  const key = `${id}:${variant}`;
  let picture = pictures.get(key);
  if (!picture) {
    picture = queue.then(() => photograph(skin, variant)).catch(() => face(skin));
    queue = picture.catch(() => {});
    pictures.set(key, picture);
  }
  return picture;
}
