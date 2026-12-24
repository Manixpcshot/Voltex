import { Logo } from "./Logo";

/** Startup screen: the Voltex V with a ring turning around it. */
export function SplashScreen({ label }: { label: string }) {
  return (
    <div className="splash" role="status" aria-live="polite">
      <div className="splash__mark">
        <svg className="splash__ring" viewBox="0 0 200 200" aria-hidden="true" focusable="false">
          <defs>
            <linearGradient id="splash-ring" x1="0" y1="0" x2="1" y2="1">
              <stop offset="0" stopColor="#7C3AED" />
              <stop offset="1" stopColor="#22D3EE" />
            </linearGradient>
          </defs>
          <circle cx="100" cy="100" r="92" fill="none" stroke="rgba(148,163,184,0.14)" strokeWidth="4" />
          <circle
            cx="100"
            cy="100"
            r="92"
            fill="none"
            stroke="url(#splash-ring)"
            strokeWidth="4"
            strokeLinecap="round"
            strokeDasharray="150 430"
          />
        </svg>
        <div className="splash__logo">
          <Logo size={92} id="splash" />
        </div>
      </div>
      <div className="splash__label">{label}</div>
    </div>
  );
}
