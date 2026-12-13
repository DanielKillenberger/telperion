type Image = { type: "image_url"; image_url: { url: string } };
type Turn = { key: string; model: string; prompt: string; photos: string[]; signal: AbortSignal };
interface OAuth {
  authorize: string;
  exchange: string;
}
export interface Provider {
  name: string;
  model: string;
  oauth?: OAuth;
  complete(turn: Turn): Promise<string>;
}

async function post(url: string, headers: Record<string,string>, body: unknown, signal?: AbortSignal) {
  const res = await fetch(url, {
    method: "POST", credentials: "omit", redirect: "error", referrerPolicy: "no-referrer",
    headers: { "Content-Type": "application/json", ...headers }, body: JSON.stringify(body), signal,
  });
  if (!res.ok) throw Error("Provider request failed (" + res.status + "). Check sign-in, model and credit.");
  return res.json();
}

function compatible(name: string, root: string, model: string, oauth?: OAuth): Provider {
  return {
    name, model, oauth,
    async complete({key, model, prompt, photos, signal}) {
      const images: Image[] = photos.map(url => ({ type:"image_url", image_url:{url} }));
      const content = [{type:"text",text:prompt}, ...images];
      const reply = await post(root + "/chat/completions", {Authorization:"Bearer " + key},
        { model, messages:[{role:"user",content}] }, signal);
      return reply.choices?.[0]?.message?.content;
    },
  };
}

export const router = compatible("OpenRouter","https://openrouter.ai/api/v1","openai/gpt-4.1", {
  authorize: "https://openrouter.ai/auth", exchange: "https://openrouter.ai/api/v1/auth/keys",
});
export const providers: Provider[] = [
  router,
  compatible("OpenAI","https://api.openai.com/v1","gpt-4.1"),
  compatible("Gemini","https://generativelanguage.googleapis.com/v1beta/openai","gemini-2.5-flash"),
  {
    name:"Anthropic", model:"claude-sonnet-4-6",
    async complete({key, model, prompt, photos, signal}) {
      const images = photos.map(url => ({
        type:"image", source:{type:"base64",media_type:"image/png",data:url.split(",")[1]},
      }));
      const content = [{type:"text",text:prompt}, ...images];
      const reply = await post("https://api.anthropic.com/v1/messages",{
        "x-api-key":key, "anthropic-version":"2023-06-01", "anthropic-dangerous-direct-browser-access":"true",
      }, { model, messages:[{role:"user",content}], max_tokens:1500 }, signal);
      return reply.content?.find((item:{type:string}) => item.type === "text")?.text;
    },
  },
];

function encode(bytes: Uint8Array) {
  return btoa(String.fromCharCode(...bytes)).replaceAll("+","-").replaceAll("/","_").replace(/=+$/,"");
}

export async function pkce(oauth: OAuth, callback: string) {
  const verifier = encode(crypto.getRandomValues(new Uint8Array(32)));
  const state = encode(crypto.getRandomValues(new Uint8Array(32)));
  const hash = await crypto.subtle.digest("SHA-256",new TextEncoder().encode(verifier));
  const url = new URL(oauth.authorize);
  url.search = new URLSearchParams({
    callback_url:callback, state, code_challenge:encode(new Uint8Array(hash)), code_challenge_method:"S256",
  }).toString();
  return { url, verifier, state };
}

export async function exchange(oauth: OAuth, pending: {state:string;verifier:string}, query: URLSearchParams) {
  const code = query.get("code");
  if (!code || !pending.state || query.get("state") !== pending.state ||
      query.getAll("state").length !== 1 || query.getAll("code").length !== 1) throw Error("Invalid sign-in response");
  const {key} = await post(oauth.exchange, {}, {
    code, code_verifier:pending.verifier, code_challenge_method:"S256",
  });
  if (typeof key !== "string" || !key) throw Error("Incomplete sign-in");
  return key;
}

// Only the initiating Studio tab has the verifier. Keep the working tree and
// uploaded photos in place while the user signs in in a separate tab.
export async function signIn(oauth: OAuth, signal: AbortSignal) {
  const popup = window.open("about:blank","_blank");
  if (!popup) throw Error("Allow pop-ups for sign-in");
  popup.opener = null;
  const pending = await pkce(oauth,location.origin + location.pathname);
  const channel = new BroadcastChannel("studio-fit");
  try {
    const query = await new Promise<URLSearchParams>((resolve,reject) => {
      const cancel = () => reject(Error("Sign-in cancelled"));
      if (signal.aborted) return cancel();
      signal.addEventListener("abort",cancel,{once:true});
      channel.onmessage = ({data}) => {
        const query = new URLSearchParams(data);
        if (query.get("state") === pending.state) resolve(query);
      };
      popup.location.href = pending.url.href;
    });
    return await exchange(oauth,pending,query);
  } finally {
    channel.close();
  }
}

export function callback() {
  const query = new URLSearchParams(location.search);
  if (!query.has("state") || !query.has("code")) return false;
  history.replaceState(null,"",location.pathname);
  const channel = new BroadcastChannel("studio-fit");
  channel.postMessage(query.toString());
  channel.close();
  document.body.textContent = "Return to the Studio tab where you started sign-in.";
  window.close();
  return true;
}
