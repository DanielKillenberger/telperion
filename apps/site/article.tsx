import { createRoot } from "react-dom/client";
import { Header } from "./Header";

createRoot(document.getElementById("mast")!).render(
  <Header current={location.pathname.startsWith("/use") ? "Use it" : "About"}/>
);
