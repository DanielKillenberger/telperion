/* A tree's picture as small as the library takes it, in a format this browser
 * writes. Asked for a format it does not write, a browser answers with a PNG,
 * which is too large; Safari does so for WebP and writes JPEG. */

export async function smallPicture(encode: (type: string, quality: number) => Promise<Blob>, limit: number, qualities: number[]): Promise<Blob> {
  let written = false;
  for (const type of ["image/webp", "image/jpeg"])
    for (const quality of qualities) {
      const blob = await encode(type, quality);
      if (blob.type !== type) break;
      if (blob.size <= limit) return blob;
      written = true;
    }
  throw Error(written ? "Cannot encode a picture under 60 KiB in this browser."
    : "This browser cannot write the picture the library needs. Try another one.");
}
