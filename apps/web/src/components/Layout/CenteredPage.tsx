import type { FC, ReactNode } from "react";

type CenteredPageProps = {
  children: ReactNode;
};

export const CenteredPage: FC<CenteredPageProps> = ({ children }) => {
  return (
    <div className="flex min-h-[70vh] items-center justify-center px-4">
      <div className="w-full max-w-md text-center">{children}</div>
    </div>
  );
};
