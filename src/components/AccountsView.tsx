import { useState, type FormEvent } from "react";

import type { AccountStore } from "../api";
import { useI18n } from "../language";
import { IconPlus, IconUser } from "./Icons";

interface AccountsViewProps {
  store: AccountStore | null;
  busy: boolean;
  onAdd: (name: string) => Promise<boolean>;
  onActivate: (id: string) => void;
  onRemove: (id: string) => void;
}

export function AccountsView({ store, busy, onAdd, onActivate, onRemove }: AccountsViewProps) {
  const { t } = useI18n();
  const [name, setName] = useState("");
  const accounts = store?.accounts ?? [];

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    if (busy || name.trim().length === 0) return;
    const added = await onAdd(name);
    if (added) setName("");
  };

  return (
    <>
      <section className="card">
        <div className="card__head">
          <span className="card__title">{t("accounts.add")}</span>
        </div>
        <p className="card__hint">{t("accounts.hint")}</p>
        <form className="toolbar" onSubmit={submit} style={{ marginBlockStart: 12 }}>
          <label className="search" style={{ minWidth: 260, flex: 1 }}>
            <IconUser size={15} />
            <input
              type="text"
              value={name}
              maxLength={16}
              placeholder={t("accounts.placeholder")}
              onChange={(event) => setName(event.target.value)}
            />
          </label>
          <button
            type="submit"
            className="button button--primary"
            disabled={busy || name.trim().length === 0}
          >
            <IconPlus size={14} />
            {t("accounts.addButton")}
          </button>
        </form>
      </section>

      <section className="card">
        <div className="card__head">
          <span className="card__title">{t("accounts.list")}</span>
          <span className="badge badge--muted num">{accounts.length}</span>
        </div>
        {accounts.length === 0 ? (
          <div className="empty">{t("accounts.empty")}</div>
        ) : (
          <div className="list">
            {accounts.map((account) => {
              const isActive = store?.activeId === account.id;
              return (
                <div key={account.id} className={`row${isActive ? " row--selected" : ""}`}>
                  <div className="row__main">
                    <span className="row__title">{account.name}</span>
                    <span className="row__meta">
                      <span className="num" style={{ overflowWrap: "anywhere" }}>
                        {account.uuid}
                      </span>
                      {isActive ? (
                        <span className="badge badge--success">{t("accounts.active")}</span>
                      ) : null}
                    </span>
                  </div>
                  <div className="row__actions" style={{ display: "flex", gap: 8 }}>
                    {!isActive ? (
                      <button
                        type="button"
                        className="button button--sm button--primary"
                        disabled={busy}
                        onClick={() => onActivate(account.id)}
                      >
                        {t("accounts.use")}
                      </button>
                    ) : null}
                    <button
                      type="button"
                      className="button button--sm"
                      disabled={busy}
                      onClick={() => onRemove(account.id)}
                    >
                      {t("accounts.remove")}
                    </button>
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </section>
    </>
  );
}
