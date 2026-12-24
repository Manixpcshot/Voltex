import type { ReactNode } from "react";

interface TopBarProps {
  title: string;
  subtitle: string;
  actions?: ReactNode;
}

export function TopBar({ title, subtitle, actions }: TopBarProps) {
  return (
    <header className="topbar">
      <div className="topbar__titles">
        <h1 className="topbar__title">{title}</h1>
        <p className="topbar__subtitle">{subtitle}</p>
      </div>
      {actions ? <div className="topbar__actions">{actions}</div> : null}
    </header>
  );
}
