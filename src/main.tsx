import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "./styles/index.css";
import "./i18n";
import { AppShell } from "./app/layout/AppShell";
import { applyPreviewParams } from "./app/previewParams";

applyPreviewParams();

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <AppShell />
  </StrictMode>,
);
