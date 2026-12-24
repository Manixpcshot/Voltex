/**
 * Letter avatar for an offline account. Deliberately not a Minecraft skin:
 * skins and character art are not used anywhere in the launcher.
 */
const PALETTES: Array<[string, string]> = [
  ["#7C3AED", "#22D3EE"],
  ["#22D3EE", "#7C3AED"],
  ["#F472B6", "#7C3AED"],
  ["#34D399", "#22D3EE"],
  ["#FBBF24", "#F472B6"],
];

function paletteFor(name: string): [string, string] {
  let hash = 0;
  for (const char of name) hash = (hash * 31 + char.charCodeAt(0)) >>> 0;
  return PALETTES[hash % PALETTES.length];
}

interface AvatarProps {
  name: string;
  size?: number;
}

export function Avatar({ name, size = 36 }: AvatarProps) {
  const [from, to] = paletteFor(name);
  return (
    <span
      className="avatar"
      aria-hidden="true"
      style={{
        width: size,
        height: size,
        fontSize: Math.round(size * 0.42),
        background: `linear-gradient(135deg, ${from}, ${to})`,
      }}
    >
      {name.charAt(0).toUpperCase()}
    </span>
  );
}
