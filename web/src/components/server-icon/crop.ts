/** Which square of a picture is shown: the shift of its middle in frames, and how much it is enlarged. */
export interface Crop {
  x: number;
  y: number;
  zoom: number;
}

export const START: Crop = { x: 0, y: 0, zoom: 1 };
/** Pixels a side of the icon the game loads. */
const ICON = 64;

/** Keeps the frame inside the picture, so the icon has no empty edge. */
export function fit(picture: HTMLImageElement, { x, y, zoom }: Crop): Crop {
  const side = Math.min(picture.naturalWidth, picture.naturalHeight);
  const clamp = (value: number, length: number) => {
    const room = ((length / side) * zoom - 1) / 2;
    return Math.min(room, Math.max(-room, value));
  };
  return { x: clamp(x, picture.naturalWidth), y: clamp(y, picture.naturalHeight), zoom };
}

/** Opens a file or an address of this panel; fails when the browser cannot draw it. */
export async function openPicture(source: Blob | string): Promise<HTMLImageElement> {
  const picture = new Image();
  // A data URL rather than a blob one: nothing has to be released later.
  picture.src = typeof source === "string" ? source : await dataUrl(source);
  await picture.decode();
  if (!picture.naturalWidth || !picture.naturalHeight) throw new Error("the picture has no size");
  return picture;
}

const dataUrl = (file: Blob) =>
  new Promise<string>((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(reader.result as string);
    reader.onerror = () => reject(reader.error ?? new Error("the file cannot be read"));
    reader.readAsDataURL(file);
  });

/** The chosen square as a PNG of the icon's size. */
export function cutIcon(picture: HTMLImageElement, { x, y, zoom }: Crop): string {
  const side = Math.min(picture.naturalWidth, picture.naturalHeight) / zoom;
  const [left, top] = [
    picture.naturalWidth / 2 - side / 2 - x * side,
    picture.naturalHeight / 2 - side / 2 - y * side,
  ];
  const draw = (
    from: CanvasImageSource,
    box: [number, number, number],
    size: number,
    smooth: boolean,
  ) => {
    const canvas = document.createElement("canvas");
    canvas.width = canvas.height = size;
    const pen = canvas.getContext("2d");
    if (!pen) throw new Error("no canvas");
    pen.imageSmoothingEnabled = smooth;
    pen.imageSmoothingQuality = "high";
    pen.drawImage(from, box[0], box[1], box[2], box[2], 0, 0, size, size);
    return canvas;
  };
  // Small pictures are pixel art and stay sharp; large ones shrink in halves, which keeps thin lines.
  if (side <= ICON) return draw(picture, [left, top, side], ICON, false).toDataURL("image/png");
  let size = ICON * 2 ** Math.min(4, Math.ceil(Math.log2(side / ICON)));
  let canvas = draw(picture, [left, top, side], size, true);
  while (size > ICON) {
    canvas = draw(canvas, [0, 0, size], size / 2, true);
    size /= 2;
  }
  return canvas.toDataURL("image/png");
}
