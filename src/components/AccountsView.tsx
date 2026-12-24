import { useState, type FormEvent } from "react";

import type { AccountStore } from "../api";
import { useI18n } from "../language";
import { Avatar } from "./Avatar";
import { IconCheck, IconChevronDown, IconPlus, IconTrash, IconUser } from "./Icons";

interface AccountsViewProps {
  store: AccountStore | null;
  busy: boolean;
  onAdd: (name: string) => Promise<boolean>;
  onActivate: (id: string) => void;
  onRemove: (id: string) => void;
}

export function AccountsView({ store, busy, onAdd, onActivate, onRemove }: AccountsViewProps) {
  const { t } = useI18n();
  const [adding, setAdding] = useState(false);
  const [name, setName] = useState("");
  const accounts = store?.accounts ?? [];

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    if (busy || name.trim().length === 0) return;
    const added = await onAdd(name);
    if (added) {
      setName("");
      setAdding(false);
    }
  };

  return (
    <section className="card accounts">
      <div className="accounts__head">
        <div>
          <h2 className="accounts__title">{t("accounts.title")}</h2>
          <p className="card__hint">{t("accounts.subtitle")}</p>
        </div>
        <button
          type="button"
          className="button button--primary"
          aria-expanded={adding}
          onClick={() => setAdding((value) => !value)}
        >
          <IconPlus size={14} />
          {t("accounts.addButton")}
          <span className={`accounts__chev${adding ? " accounts__chev--open" : ""}`}>
            <IconChevronDown size={14} />
          </span>
        </button>
      </div>

      {adding ? (
        <form className="accounts__add" onSubmit={submit}>
          <label className="search" style={{ flex: 1, minWidth: 220 }}>
            <IconUser size={15} />
            <input
              type="text"
              value={name}
              maxLength={16}
              autoFocus
              placeholder={t("accounts.placeholder")}
              onChange={(event) => setName(event.target.value)}
            />
          </label>
          <button type="submit" className="button button--primary" disabled={busy || name.trim().length === 0}>
            {t("accounts.addButton")}
          </button>
          <p className="field__hint accounts__add-hint">{t("accounts.hint")}</p>
        </form>
      ) : null}

      {accounts.length === 0 ? (
        <div className="empty">{t("accounts.empty")}</div>
      ) : (
        <ul className="account-list">
          {accounts.map((account) => {
            const isActive = store?.activeId === account.id;
            return (
              <li key={account.id} className={`account-row${isActive ? " account-row--active" : ""}`}>
                <button
                  type="button"
                  className="account-row__main"
                  onClick={() => {
                    if (!isActive && !busy) onActivate(account.id);
                  }}
                  disabled={busy}
                  aria-pressed={isActive}
                >
                  <Avatar name={account.name} size={40} />
                  <span className="account-row__text">
                    <span className="account-row__name">{account.name}</span>
                    <span className="account-row__sub">{t("accounts.offline")}</span>
                  </span>
                  {isActive ? (
                    <span className="badge badge--success account-row__badge">
                      <IconCheck size={12} />
                      {t("accounts.active")}
                    </span>
                  ) : null}
                </button>
                <button
                  type="button"
                  className="icon-button account-row__delete"
                  onClick={() => onRemove(account.id)}
                  disabled={busy}
                  aria-label={`${t("accounts.remove")} ${account.name}`}
                  title={t("accounts.remove")}
                >
                  <IconTrash size={16} />
                </button>
              </li>
            );
          })}
        </ul>
      )}
    </section>
  );
}
