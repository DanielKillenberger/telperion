export async function photo(file: File) {
  const image = await createImageBitmap(file);
  const canvas = document.createElement("canvas");
  const scale = Math.min(1,1568 / Math.max(image.width,image.height));
  canvas.width = Math.max(1,Math.round(image.width * scale));
  canvas.height = Math.max(1,Math.round(image.height * scale));
  canvas.getContext("2d")!.drawImage(image,0,0,canvas.width,canvas.height);
  image.close();
  return canvas.toDataURL("image/png");
}

export async function research(text: string, signal:AbortSignal) {
  const pages = [];
  for (const url of new Set(text.match(/https?:\/\/[^\s]+/g))) {
    try {
      const response = await fetch(url,{credentials:"omit",referrerPolicy:"no-referrer",signal});
      if (!response.ok || !response.headers.get("content-type")?.startsWith("text/")) throw Error();
      const content = await response.text();
      // Extract text without mounting remote markup or loading its subresources.
      const template = document.createElement("template");
      template.innerHTML = content;
      template.content.querySelectorAll("script,style").forEach(node => node.remove());
      const article = template.content.textContent?.trim();
      if (!article) throw Error();
      pages.push("Research from " + url + "\n" + article.slice(0,16000));
    } catch {
      signal.throwIfAborted();
      throw Error("Couldn’t read " + url + ". Replace the link with pasted text.");
    }
  }
  return [text,...pages].join("\n");
}
