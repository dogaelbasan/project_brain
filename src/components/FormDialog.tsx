import { useEffect, useRef, useState, type FormEvent } from "react";
import { toApiError } from "../api";

export interface Field {
  name: string;
  label: string;
  value?: string;
  hint?: string;
  optional?: boolean;
  /** Shows a list to choose from instead of a text field. */
  options?: { value: string; label: string }[];
}

export interface DialogSpec {
  title: string;
  message?: string;
  /** A list below the message. */
  items?: string[];
  fields?: Field[];
  submit: string;
  danger?: boolean;
  /** The dialog closes when this succeeds and shows the error when it fails. */
  onSubmit: (values: Record<string, string>) => Promise<void>;
  /** A second action, such as removing the item that is being edited. */
  extra?: { label: string; run: () => Promise<void> };
}

export function FormDialog({ spec, onClose }: { spec: DialogSpec; onClose: () => void }) {
  const ref = useRef<HTMLDialogElement>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [values, setValues] = useState(() =>
    Object.fromEntries(
      (spec.fields ?? []).map((f) => [f.name, f.value ?? f.options?.[0]?.value ?? ""]),
    ),
  );

  useEffect(() => {
    const dialog = ref.current;
    dialog?.showModal();
    return () => dialog?.close();
  }, []);

  async function run(action: () => Promise<void>) {
    setBusy(true);
    setError(null);
    try {
      await action();
      onClose();
    } catch (e) {
      setError(toApiError(e).message);
      setBusy(false);
    }
  }

  function submit(event: FormEvent) {
    event.preventDefault();
    void run(() => spec.onSubmit(values));
  }

  return (
    <dialog
      ref={ref}
      onCancel={(e) => {
        e.preventDefault();
        onClose();
      }}
    >
      <form onSubmit={submit}>
        <h2>{spec.title}</h2>
        {spec.message && <p>{spec.message}</p>}
        {spec.items && spec.items.length > 0 && (
          <ul>
            {spec.items.map((item, i) => (
              <li key={i}>{item}</li>
            ))}
          </ul>
        )}
        {spec.fields?.map((field, i) => {
          const props = {
            value: values[field.name],
            autoFocus: i === 0,
            onChange: (e: { target: { value: string } }) =>
              setValues((v) => ({ ...v, [field.name]: e.target.value })),
          };
          return (
            <label key={field.name}>
              <span>
                {field.label}
                {field.optional && <em> (optional)</em>}
              </span>
              {field.options ? (
                <select {...props}>
                  {field.options.map((o) => (
                    <option key={o.value} value={o.value}>
                      {o.label}
                    </option>
                  ))}
                </select>
              ) : (
                <input
                  {...props}
                  required={!field.optional}
                  autoComplete="off"
                  autoCorrect="off"
                  autoCapitalize="off"
                  spellCheck={false}
                />
              )}
              {field.hint && <small>{field.hint}</small>}
            </label>
          );
        })}
        {error && (
          <p className="error" role="alert">
            {error}
          </p>
        )}
        <div className="dialog-actions">
          {spec.extra && (
            <button
              type="button"
              className="danger push-left"
              disabled={busy}
              onClick={() => void run(spec.extra!.run)}
            >
              {spec.extra.label}
            </button>
          )}
          <button type="button" onClick={onClose}>
            Cancel
          </button>
          <button type="submit" className={spec.danger ? "danger" : "primary"} disabled={busy}>
            {spec.submit}
          </button>
        </div>
      </form>
    </dialog>
  );
}
