import { useEffect, useRef, useState } from "react";
import { loop } from "./fit/tools";
import { providers, router, signIn, type Provider } from "./fit/providers";
import { photo, research } from "./fit/research";
import type { FitSession } from "./fit/session";
import { Live, type Studio } from "./fit/Live";
import { Specimen } from "./fit/Specimen";
import "./fit.css";

const account = "telperion.fit.account";
const credential = "telperion.fit.secret";
function saved() {
  try { return providers.find(p => p.name === sessionStorage.getItem(account) && sessionStorage.getItem(credential)); }
  catch { return undefined; }
}

export function Fit({fit,studio}:{fit:FitSession;studio:Studio}) {
  const [provider,setProvider] = useState(saved);
  const [model,setModel] = useState(provider?.model ?? "");
  const [choice,setChoice] = useState(router);
  const [text,setText] = useState("");
  const [photos,setPhotos] = useState<string[]>([]);
  const [chat,setChat] = useState<string[]>([]);
  const [busy,setBusy] = useState(false);
  const [dev,setDev] = useState(false);
  const task = useRef<AbortController | null>(null);
  const [preview,setPreview] = useState("");
  const log = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (log.current) log.current.scrollTop = log.current.scrollHeight;
  },[chat,fit.entries]);
  useEffect(() => setPreview(""),[fit.head,fit.session,fit.pairedPayload]);
  const connected = provider?.name ?? fit.session;
  const say = (line:string) => setChat(lines => [...lines,line]);
  const connect = (next:Provider,key:string) => {
    if (!key.trim()) throw Error("Empty credential");
    sessionStorage.setItem(credential,key.trim());
    sessionStorage.setItem(account,next.name);
    setProvider(next);
    setModel(next.model);
  };
  const disconnect = () => {
    if (provider) {
      sessionStorage.removeItem(credential);
      sessionStorage.removeItem(account);
      setProvider(undefined);
    } else fit.disconnect();
    setPhotos([]);
    setChat([]);
    fit.setError("");
  };
  async function run(action:(signal:AbortSignal)=>Promise<void>) {
    if (task.current) return;
    const controller = new AbortController();
    task.current = controller;
    fit.setError("");
    setBusy(true);
    try { await action(controller.signal); }
    catch (error) { if (!controller.signal.aborted) fit.setError(String(error)); }
    finally { setBusy(false); task.current = null; }
  }
  const upload = (files: FileList) => run(async () => {
    const images = await Promise.all([...files].map(photo));
    setPhotos(previous => [...previous,...images]);
  });
  const send = () => run(async signal => {
    if (!provider) {
      await fit.message(text,photos);
      setText("");
      setPhotos([]);
      return;
    }
    const key = sessionStorage.getItem(credential);
    if (!key || sessionStorage.getItem(account) !== provider.name) throw Error("Please reconnect");
    const prompt = await research(text,signal);
    const request = "You · " + prompt;
    say("You · " + text);
    setText("");
    await loop(fit.tools,[...chat,request],photos,
      (prompt,images) => provider.complete({key,model,prompt,photos:images,signal}),say,signal);
  });
  return <section className="fit" aria-label="AI Fit">
    <div className="line"><h2>AI Fit</h2><span className="step-badge">Step {fit.head}</span></div>
    {!connected && <p>Compare a tree with field notes and photos. Keep the changes you like.</p>}
    {!fit.session && <><Live fit={fit} studio={studio}/><Specimen draft={studio.draft}/></>}
    {!connected ? <>
      <section className="fit-card" aria-labelledby="fit-chat">
        <h3 id="fit-chat">Chat in this page</h3>
        <p>Sign in once and talk to a vision model here. OpenRouter uses its own credits; your model receives the conversation, references and requested views.</p>
        {providers.filter(p=>p.oauth).map(p=><button className="accent" key={p.name} disabled={busy}
          onClick={()=>run(async signal=>{
            const key = await signIn(p.oauth!,signal);
            signal.throwIfAborted();
            connect(p,key);
          })}>Sign in with {p.name} ↗</button>)}
        <details><summary>Advanced: Use API Key</summary>
          <form onSubmit={event => {
            event.preventDefault();
            const key = String(new FormData(event.currentTarget).get("key"));
            void run(async () => connect(choice,key));
          }}>
            <select aria-label="Provider" value={choice.name} onChange={e=>setChoice(providers[e.target.selectedIndex])}>
              {providers.map(p=><option key={p.name}>{p.name}</option>)}
            </select>
            <div className="line">
              <input key={choice.name} type="password" name="key" autoComplete="off" required placeholder="API key" aria-label="API key"/>
              <button disabled={busy}>Connect</button>
            </div>
            <p>Stored in this tab. Sent directly to {choice.name}.</p>
          </form>
        </details>
      </section>
      <details className="fit-dev">
        <summary>Developer: Local CLI bridge</summary>
        <p>For a clone of this repository: the fit-tree skill drives Studio from a signed-in terminal agent.</p>
        <code>node scripts/studio-bridge.mjs SESSION {location.origin.startsWith("https:") ? location.origin : ""}</code>
        <form className="line" onSubmit={event => {
          event.preventDefault();
          const token = String(new FormData(event.currentTarget).get("code")).trim();
          void run(() => fit.pair(token,dev));
        }}>
          <input type="password" name="code" required placeholder="Pairing code" aria-label="Pairing code" autoComplete="off"/>
          <button disabled={busy}>Pair</button>
        </form>
        {["localhost","127.0.0.1"].includes(location.hostname) &&
          <label className="line fit-check"><input type="checkbox" checked={dev} onChange={e=>setDev(e.target.checked)}/>Use Vite middleware</label>}
      </details>
    </> : <>
      <div className="line"><strong>{connected}</strong><button onClick={disconnect} disabled={busy}>Disconnect</button></div>
      {provider ? <label>Vision model<input value={model} disabled={busy} onChange={e=>setModel(e.target.value)}/></label>
        : <p>Local inbox · Keep your terminal agent reading refs. Age and seed come from the brief.</p>}
      <div ref={log} className="fit-chat" role="log">{chat.map((line,i)=><p key={i}>{line}</p>)}
        {fit.entries.filter(e=>e.event==="brief").map((e,i)=><p key={"b"+i}>{e.reply ?? e.note}</p>)}
      </div>
      <div className="fit-input" onDragOver={e=>e.preventDefault()} onDrop={e=>{
        e.preventDefault();
        void upload(e.dataTransfer.files);
      }}>
        <textarea value={text} disabled={busy} onChange={e=>setText(e.target.value)}
          aria-label="Research and message" placeholder="Paste research, a URL or a correction…"/>
        <div className="fit-images">{photos.map((src,i)=><button key={i} disabled={busy}
          onClick={()=>setPhotos(photos.filter((_,n)=>i!==n))} aria-label={"Remove reference "+(i+1)}>
          <img alt="" src={src}/>×</button>)}</div>
        <div className="line"><label>+ Drop or add photos<input type="file" multiple disabled={busy} accept="image/*"
          onChange={e=>{void upload(e.target.files!);e.target.value="";}}/></label>
          <button className="accent" onClick={send} disabled={busy || (!text.trim()&&!photos.length) || (!!provider&&!model.trim())}>Send</button>
        </div>
      </div>
    </>}
    {busy && <button onClick={()=>task.current?.abort()}>Working… Stop</button>}
    {fit.error && <p role="alert">{fit.error}</p>}
    <div className="line fit-timeline-head"><strong>Timeline</strong><button onClick={()=> {
      try { setPreview(JSON.stringify(fit.payload(),null,2)); }
      catch(e) { fit.setError(String(e)); }
    }}>Export ↗</button></div>
    {preview && <div>
      <strong>Ready for Public Library</strong>
      <textarea readOnly value={preview} aria-label="Library payload" onFocus={e=>e.target.select()}/>
      <div className="line"><a download="tree.json" href={"data:application/json;charset=utf-8,"+encodeURIComponent(preview)}>Download JSON</a>
        <button onClick={()=>setPreview("")}>Close</button></div>
    </div>}
    <ol>{[...fit.entries].reverse().filter(e=>e.event==="iter").map(e=>
      <li key={e.iter} aria-current={fit.head===e.iter}>
        <div className="line"><span>#{e.iter} {e.parent!=null && "← "+e.parent} · {e.note || "Patch"}</span>
          {e.iter!==fit.head && !e.refusal && <button disabled={busy} onClick={()=>run(()=>fit.tools.revert(e.iter))}>Revert</button>}</div>
        {e.refusal && <p>{e.refusal}</p>}
        {Object.entries(e.set ?? {}).map(([path,value])=><details key={path}>
          <summary>{path.split("/").pop()} → {String(value)}</summary>{path}
        </details>)}
      </li>)}</ol>
  </section>;
}
