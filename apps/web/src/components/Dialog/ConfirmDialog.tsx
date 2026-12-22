import Button from "@web/components/Button/Button";
import { type FC, useEffect, useId, useRef } from "react";

type ConfirmDialogProps = {
  title: string;
  text: string;
  action: string;
  onConfirm: () => void;
  onClose: () => void;
};

export const ConfirmDialog: FC<ConfirmDialogProps> = ({
  title,
  text,
  action,
  onConfirm,
  onClose,
}) => {
  const dialog = useRef<HTMLDialogElement>(null);
  const titleId = useId();

  useEffect(() => {
    dialog.current?.showModal();
  }, []);

  return (
    <dialog
      ref={dialog}
      aria-labelledby={titleId}
      onClose={onClose}
      className="m-auto w-[min(28rem,calc(100vw-2rem))] rounded-xl border border-line bg-surface p-6 text-fg backdrop:bg-black/50"
    >
      <h2 id={titleId} className="section-title">
        {title}
      </h2>
      <p className="mt-2 text-muted">{text}</p>
      <div className="mt-6 flex flex-col-reverse gap-3 sm:flex-row sm:justify-end">
        <Button variant="secondary" onClick={() => dialog.current?.close()}>
          Cancel
        </Button>
        <Button onClick={onConfirm}>{action}</Button>
      </div>
    </dialog>
  );
};
