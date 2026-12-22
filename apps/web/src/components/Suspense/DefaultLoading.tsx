import { JarMark } from "@web/components/Brand/JarMark";
import type { FC } from "react";

type DefaultLoadingProps = {
  label?: string;
};

export const DefaultLoading: FC<DefaultLoadingProps> = ({ label = "Loading" }) => (
  <div role="status" className="app-loading flex flex-col items-center gap-3 py-16 text-muted">
    <JarMark className="size-24 text-fg" swinging />
    <p>{label}</p>
  </div>
);
