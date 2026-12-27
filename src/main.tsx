import React from "react";
import ReactDOM from "react-dom/client";

// Self-hosted brand fonts (no network requests at runtime).
import "@fontsource/inter/400.css";
import "@fontsource/inter/500.css";
import "@fontsource/inter/600.css";
import "@fontsource/space-grotesk/500.css";
import "@fontsource/space-grotesk/600.css";
import "@fontsource/space-grotesk/700.css";
import "@fontsource/vazirmatn/400.css";
import "@fontsource/vazirmatn/500.css";
import "@fontsource/vazirmatn/700.css";

import "./styles/theme.css";
import "./styles/app.css";
import "./styles/polish.css";
import App from "./App";

const container = document.getElementById("root");
if (!container) {
  throw new Error("root element missing");
}

ReactDOM.createRoot(container).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
