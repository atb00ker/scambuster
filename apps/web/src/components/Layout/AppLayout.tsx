import { JarMark } from "@web/components/Brand/JarMark";
import path from "@web/routes/path";
import { type FC, useEffect, useRef } from "react";
import { Link, Outlet, useLocation } from "react-router-dom";

export const AppLayout: FC = () => {
  const { pathname, state } = useLocation();
  const main = useRef<HTMLElement>(null);
  const shown = useRef(pathname);

  // A new page starts at its top and is announced.
  useEffect(() => {
    if (shown.current === pathname) return;
    shown.current = pathname;
    window.scrollTo(0, 0);
    main.current?.focus({ preventScroll: true });
  }, [pathname]);

  return (
    <div className="mx-auto w-full max-w-160 px-5 pb-12">
      <header className="flex items-center justify-between gap-4 py-6">
        <Link to={path.report} className="flex items-center gap-3 text-xl font-bold">
          <JarMark className="size-9" />
          Scambuster
        </Link>
        {pathname === path.help ? (
          <Link to={path.report} className="text-link py-2">
            {state ? "Report Another" : "Report A Link"}
          </Link>
        ) : (
          <Link to={path.help} className="text-link py-2">
            Get Help
          </Link>
        )}
      </header>
      <main ref={main} tabIndex={-1} className="pt-5 outline-none">
        <Outlet />
      </main>
    </div>
  );
};
