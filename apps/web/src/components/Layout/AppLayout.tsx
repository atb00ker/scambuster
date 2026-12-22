import { JarMark } from "@web/components/Brand/JarMark";
import { HELPLINE } from "@web/emergency";
import { useDraft } from "@web/report/DraftContext";
import path from "@web/routes/path";
import { type FC, useEffect, useRef } from "react";
import type { IconType } from "react-icons";
import { LuBookOpen, LuFilePen, LuHouse, LuLifeBuoy, LuPhone } from "react-icons/lu";
import { Link, NavLink, Outlet, useLocation } from "react-router-dom";

type Destination = { to: string; label: string; icon: IconType };

const DESTINATIONS: Destination[] = [
  { to: path.home, label: "Home", icon: LuHouse },
  { to: path.report, label: "Report", icon: LuFilePen },
  { to: path.help, label: "Get Help", icon: LuLifeBuoy },
  { to: path.examples, label: "Examples", icon: LuBookOpen },
];

const Helpline: FC = () => (
  <a
    href={`tel:${HELPLINE}`}
    className="flex min-h-11 items-center justify-center gap-2 bg-band px-4 py-2 text-center text-on-band hover:underline"
  >
    <LuPhone aria-hidden className="shrink-0" />
    <span>
      Money left your account? <strong>Call {HELPLINE} now</strong>
    </span>
  </a>
);

export const AppLayout: FC = () => {
  const { pathname } = useLocation();
  const { problem } = useDraft();
  const main = useRef<HTMLElement>(null);
  const shown = useRef(pathname);

  // A new screen starts at its top and is announced, unless the screen moved to a field to correct.
  useEffect(() => {
    if (shown.current === pathname) return;
    shown.current = pathname;
    if (problem) return;
    window.scrollTo(0, 0);
    main.current?.focus({ preventScroll: true });
  }, [pathname, problem]);

  return (
    <div className="flex min-h-dvh flex-col pb-[calc(4rem+env(safe-area-inset-bottom))] sm:pb-0">
      <a
        href="#main"
        className="absolute top-2 left-2 z-20 -translate-y-20 rounded-lg bg-accent px-4 py-2 font-semibold text-on-accent focus:translate-y-0"
      >
        Skip to Content
      </a>
      <Helpline />
      <header className="border-b border-line">
        <div className="mx-auto flex max-w-6xl items-center justify-between gap-6 px-4 py-3 sm:px-6">
          <Link to={path.home} className="flex items-center gap-2.5 text-xl font-bold">
            <JarMark className="size-9" />
            Scambuster
          </Link>
          <nav aria-label="Main" className="hidden gap-1 sm:flex">
            {DESTINATIONS.slice(1).map(({ to, label }) => (
              <NavLink
                key={to}
                to={to}
                className="flex min-h-11 items-center rounded-lg px-4 font-semibold text-muted hover:bg-raised hover:text-fg aria-[current=page]:bg-tint aria-[current=page]:text-accent"
              >
                {label}
              </NavLink>
            ))}
          </nav>
        </div>
      </header>

      <main
        id="main"
        ref={main}
        tabIndex={-1}
        className="mx-auto w-full max-w-6xl flex-1 px-4 py-8 outline-none sm:px-6 sm:py-12"
      >
        <Outlet />
      </main>

      <footer className="border-t border-line">
        <p className="mx-auto max-w-6xl px-4 py-6 text-sm text-muted sm:px-6">
          Scambuster never opens the address you report, never sends a report and keeps no copy of
          it. It is a personal project and does not belong to any bank or authority.
        </p>
      </footer>

      <nav
        aria-label="Main"
        className="fixed inset-x-0 bottom-0 z-10 grid grid-cols-4 border-t border-line bg-surface pb-[env(safe-area-inset-bottom)] sm:hidden"
      >
        {DESTINATIONS.map(({ to, label, icon: Icon }) => (
          <NavLink
            key={to}
            to={to}
            className="flex h-16 flex-col items-center justify-center gap-1 text-sm text-muted aria-[current=page]:font-semibold aria-[current=page]:text-accent"
          >
            <Icon aria-hidden className="size-5" />
            {label}
          </NavLink>
        ))}
      </nav>
    </div>
  );
};
