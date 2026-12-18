import { useState, type FormEvent, type ReactNode } from 'react';
import { ApiError } from '../api/client';
import { label } from '../lib/format';
import { initial, toValues, type Field, type Values } from './formValues';
import { ErrorBox } from './ui';

interface Props {
  fields?: Field[];
  submit: string;
  onSubmit: (values: Values) => Promise<unknown>;
  /** Called after success, and after a stale-version conflict so the record is refetched. */
  onDone?: () => void;
  success?: string;
  keep?: boolean;
  danger?: boolean;
  confirm?: string;
  children?: ReactNode;
}

export function ActionForm({ fields = [], submit, onSubmit, onDone, success = 'Saved.', keep, danger, confirm, children }: Props) {
  const fresh = () => Object.fromEntries(fields.map((f) => [f.name, initial(f)]));
  const [state, setState] = useState(fresh);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<ApiError>();
  const [done, setDone] = useState(false);
  const set = (name: string, value: string | boolean | string[]) => setState((s) => ({ ...s, [name]: value }));

  async function handle(event: FormEvent) {
    event.preventDefault();
    if (confirm && !window.confirm(confirm)) return;
    setBusy(true);
    setError(undefined);
    setDone(false);
    try {
      await onSubmit(toValues(fields, state));
      setDone(true);
      if (!keep) setState(fresh());
      onDone?.();
    } catch (cause) {
      const failure = cause instanceof ApiError ? cause : new ApiError(0, 'client_error', String(cause));
      setError(failure);
      if (failure.code === 'stale_version') onDone?.();
    } finally {
      setBusy(false);
    }
  }

  return (
    <form className={fields.length ? 'form' : 'form inline'} onSubmit={handle}>
      {fields.map((field) => (
        <Control key={field.name} field={field} value={state[field.name] ?? initial(field)} onChange={(v) => set(field.name, v)} />
      ))}
      {children}
      {error && <ErrorBox error={error} />}
      {done && (
        <div className="alert ok" role="status">
          {success}
        </div>
      )}
      <button type="submit" className={danger ? 'danger' : undefined} disabled={busy}>
        {busy ? 'Working…' : submit}
      </button>
    </form>
  );
}

function Control({ field, value, onChange }: { field: Field; value: string | boolean | string[]; onChange: (v: string | boolean | string[]) => void }) {
  const { type = 'text', required, name } = field;
  const options = (field.options ?? []).map((o) => (typeof o === 'string' ? { value: o, label: label(o) } : o));
  const common = { name, required, 'aria-label': field.label };

  if (type === 'checkbox') {
    return (
      <label className="check">
        <input type="checkbox" name={name} checked={value as boolean} onChange={(e) => onChange(e.target.checked)} />
        {field.label}
      </label>
    );
  }
  if (type === 'multi') {
    const chosen = value as string[];
    return (
      <fieldset>
        <legend>{field.label}</legend>
        {!options.length && <span className="muted">No options available.</span>}
        {options.map((o) => (
          <label key={o.value} className="check">
            <input
              type="checkbox"
              checked={chosen.includes(o.value)}
              onChange={(e) => onChange(e.target.checked ? [...chosen, o.value] : chosen.filter((v) => v !== o.value))}
            />
            {o.label}
          </label>
        ))}
      </fieldset>
    );
  }
  const text = value as string;
  return (
    <label>
      {field.label}
      {required && <span className="req"> *</span>}
      {type === 'textarea' ? (
        <textarea {...common} rows={3} maxLength={field.maxLength} value={text} onChange={(e) => onChange(e.target.value)} />
      ) : type === 'select' ? (
        <select {...common} value={text} onChange={(e) => onChange(e.target.value)}>
          <option value="">{required ? 'Choose…' : '—'}</option>
          {options.map((o) => (
            <option key={o.value} value={o.value}>
              {o.label}
            </option>
          ))}
        </select>
      ) : (
        <input
          {...common}
          type={type === 'money' ? 'number' : type === 'datetime' ? 'datetime-local' : type}
          step={type === 'money' ? '0.01' : (field.step ?? (type === 'number' ? 'any' : undefined))}
          min={field.min}
          max={field.max}
          minLength={field.minLength}
          maxLength={field.maxLength}
          value={text}
          onChange={(e) => onChange(e.target.value)}
        />
      )}
      {field.help && <span className="muted">{field.help}</span>}
    </label>
  );
}
