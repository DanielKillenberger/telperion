import type { Connect } from "vite";
export function bridge(session:string, origin?:string, announce?:(message:string)=>void): Connect.NextHandleFunction;
