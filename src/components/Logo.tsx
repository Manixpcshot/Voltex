/**
 * The Voltex mark: an original lightning-cut "V" drawn with the brand
 * gradient (primary -> accent). No official Mojang or Microsoft artwork.
 */

const BOLT_PATH = "M 262 196 L 430 196 L 512 566 L 594 196 L 762 196 L 542 846 L 482 846 Z";

export function Logo({ size = 40, id = "voltex" }: { size?: number; id?: string }) {
  const gradientId = `${id}-gradient`;
  const maskId = `${id}-mask`;

  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 1024 1024"
      role="img"
      aria-label="Voltex"
      focusable="false"
    >
      <defs>
        <linearGradient id={gradientId} x1="0.05" y1="0" x2="0.95" y2="1">
          <stop offset="0" stopColor="#7C3AED" />
          <stop offset="1" stopColor="#22D3EE" />
        </linearGradient>
        <mask id={maskId}>
          <rect width="1024" height="1024" fill="#ffffff" />
          <rect
            x="484"
            y="470"
            width="56"
            height="420"
            transform="rotate(19 512 680)"
            fill="#000000"
          />
        </mask>
      </defs>
      <path d={BOLT_PATH} fill={`url(#${gradientId})`} mask={`url(#${maskId})`} />
    </svg>
  );
}

export function BrandLockup({ size = 40 }: { size?: number }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 1024 1024"
      role="img"
      aria-label="Voltex Launcher"
      focusable="false"
    >
      <defs>
        <linearGradient id="voltex-tile" x1="0" y1="0" x2="0.4" y2="1">
          <stop offset="0" stopColor="#1B2140" />
          <stop offset="1" stopColor="#0D0F1A" />
        </linearGradient>
        <linearGradient id="voltex-lockup" x1="0.05" y1="0" x2="0.95" y2="1">
          <stop offset="0" stopColor="#7C3AED" />
          <stop offset="1" stopColor="#22D3EE" />
        </linearGradient>
        <mask id="voltex-lockup-mask">
          <rect width="1024" height="1024" fill="#ffffff" />
          <rect
            x="484"
            y="470"
            width="56"
            height="420"
            transform="rotate(19 512 680)"
            fill="#000000"
          />
        </mask>
      </defs>
      <rect width="1024" height="1024" rx="230" fill="url(#voltex-tile)" />
      <path d={BOLT_PATH} fill="url(#voltex-lockup)" mask="url(#voltex-lockup-mask)" />
    </svg>
  );
}
