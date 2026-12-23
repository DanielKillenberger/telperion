// One tool call as a client makes it: node call.mjs <port> <folder> <tool> ['<json arguments>']
// Prints the reply's text; a picture is saved in the folder and named. Without a tool, prints the server's instructions and tools.
import { readdirSync, writeFileSync } from "node:fs";
const [port, folder, tool, json = "{}"] = process.argv.slice(2);
const at = `http://127.0.0.1:${port}/`;
if (!tool) { console.log(await (await fetch(at)).text()); process.exit(); }
const args = { session_code: "K7M4-Q2P9", ...JSON.parse(json) };
const answer = await (await fetch(at, { method: "POST", body: JSON.stringify({ jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: tool, arguments: args } }) })).json();
if (answer.error) { console.log("error", answer.error.message); process.exit(1); }
for (const part of answer.result.content) {
  if (part.type === "text") console.log(part.text);
  else {
    const name = `${folder}/picture-${String(readdirSync(folder).filter(f => f.startsWith("picture-")).length + 1).padStart(2, "0")}.jpg`;
    writeFileSync(name, Buffer.from(part.data, "base64"));
    console.log("picture:", name);
  }
}
