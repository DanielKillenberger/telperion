#!/usr/bin/env node
// Mints one gift tree token and prints its redemption URL with a QR code.
//
//   npm run gift:mint                          # local `wrangler pages dev` on :8788
//   npm run gift:mint -- --server https://telperion.example --token "$ADMIN_TOKEN"
//   npm run gift:mint -- --server https://localhost:8788 --base https://192.168.1.20:8788
//                                              # a phone on the LAN: it needs HTTPS for WebGPU
//                                              # (docs/public-library-deploy.md, "Gift trees")
//   npm run gift:mint -- --delete <gift id>    # removes a gift and its images
//
// A loopback server started with LOCAL_DEV=true mints without a token; any
// other server needs the admin token (--token or GIFT_ADMIN_TOKEN). Where
// Cloudflare Access guards /api/admin/*, set CF_ACCESS_CLIENT_ID and
// CF_ACCESS_CLIENT_SECRET to an Access service token's pair as well.
import qrcode from "qrcode-terminal";

function options(argv) {
  const out = { server: "http://localhost:8788", token: process.env.GIFT_ADMIN_TOKEN ?? "" };
  for (let i = 0; i < argv.length; i++) {
    const flag = argv[i], value = argv[i + 1];
    if (!["--server", "--token", "--base", "--delete"].includes(flag) || value === undefined)
      throw Error(`Unknown or incomplete option ${flag}. See the header of scripts/gift-mint.mjs.`);
    out[flag.slice(2)] = value;
    i++;
  }
  return out;
}

async function main() {
  const { server, token, base, delete: remove } = options(process.argv.slice(2));
  const headers = token ? { Authorization: "Bearer " + token } : {};
  const { CF_ACCESS_CLIENT_ID: accessId, CF_ACCESS_CLIENT_SECRET: accessSecret } = process.env;
  if (accessId && accessSecret) Object.assign(headers, { "CF-Access-Client-Id": accessId, "CF-Access-Client-Secret": accessSecret });
  const url = new URL(remove ? "/api/admin/gifts/" + encodeURIComponent(remove) : "/api/admin/gifts", server);
  const response = await fetch(url, { method: remove ? "DELETE" : "POST", headers });
  if (!response.ok) {
    const detail = await response.text();
    throw Error(`${response.status} from ${url.origin}: ${detail}`);
  }
  if (remove) return console.log(`Deleted gift ${remove}.`);
  const gift = await response.json();
  const link = base ? new URL(new URL(gift.url).pathname, base).href : gift.url;
  console.log(`Gift ${gift.id} reserved valley clearing ${gift.slotIndex}.`);
  console.log(`Redeem once at:\n\n  ${link}\n`);
  qrcode.generate(link, { small: true }, code => console.log(code));
  console.log("The token is shown only now; the server keeps its hash.");
}

main().catch(error => {
  console.error(error.message);
  process.exit(1);
});
