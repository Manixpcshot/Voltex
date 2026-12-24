import { useEffect, useRef, useState } from "react";

import type { AccountStore } from "../api";
import { useI18n } from "../language";
import { Avatar } from "./Avatar";
import { IconCheck } from "./Icons";

interface AccountPickerProps {
  store: AccountStore | null;
  disabled: boolean;
  onActivate: (id: string) => void;
  onManage: () => void;
}

/** Session picker shown next to PLAY: lists offline accounts, one click to switch. */
export function AccountPicker({ store, disabled, onActivate, onManage }: AccountPickerProps) {
  const { t } = useI18n();
  const [open, setOpen] = useState(false);
  const root = useRef<HTMLDivElement>(null);
  const accounts = store?.accounts ?? [];
  const active = accounts.find((account) => account.id === store?.activeId) ?? null;

  useEffect(() => {
    if (!open) return;
    const onPointer = (event: MouseEvent) => {
      if (root.current && !root.current.contains(event.target as Node)) setOpen(false);
    };
    document.addEventListener("mousedown", onPointer);
    return () => document.removeEventListener("mousedown", onPointer);
  }, [open]);

  return (
    <div className="account-picker" ref={root}>
      <button
        type="button"
        className="account-picker__button"
        onClick={() => setOpen((value) => !value)}
        disabled={disabled}
        aria-haspopup="listbox"
        aria-expanded={open}
      >
        {active ? (
          <>
            <Avatar name={active.name} size={30} />
            <span className="account-picker__text">
              <span className="account-picker__name">{active.name}</span>
              <span className="account-picker__sub">{t("accounts.offline")}</span>
            </span>
          </>
        ) : (
          <span className="account-picker__text">
            <span className="account-picker__name">{t("accounts.selectSession")}</span>
          </span>
        )}
        <span className="account-picker__chevron" aria-hidden="true">▾</span>
      </button>

      {open ? (
        <div className="account-picker__menu" role="listbox">
          {accounts.length === 0 ? (
            <div className="account-picker__empty">{t("accounts.empty")}</div>
          ) : (
            accounts.map((account) => {
              const isActive = account.id === store?.activeId;
              return (
                <button
                  key={account.id}
                  type="button"
                  role="option"
                  aria-selected={isActive}
                  className={`account-picker__item${isActive ? " account-picker__item--active" : ""}`}
                  onClick={() => {
                    setOpen(false);
                    if (!isActive) onActivate(account.id);
                  }}
                >
                  <Avatar name={account.name} size={30} />
                  <span className="account-picker__text">
                    <span className="account-picker__name">{account.name}</span>
                    <span className="account-picker__sub">{t("accounts.offline")}</span>
                  </span>
                  {isActive ? <IconCheck size={15} /> : null}
                </button>
              );
            })
          )}
          <button
            type="button"
            className="account-picker__manage"
            onClick={() => {
              setOpen(false);
              onManage();
            }}
          >
            {t("accounts.manage")}
          </button>
        </div>
      ) : null}
    </div>
  );
}
