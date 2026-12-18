export type Option = string | { value: string; label: string };

export interface Field {
  name: string;
  label: string;
  type?: 'text' | 'email' | 'password' | 'textarea' | 'number' | 'money' | 'select' | 'multi' | 'date' | 'datetime' | 'time' | 'checkbox';
  options?: readonly Option[];
  required?: boolean;
  value?: string | number | boolean | string[] | null;
  min?: number;
  max?: number;
  step?: string;
  maxLength?: number;
  minLength?: number;
  help?: string;
}

export type Values = Record<string, unknown>;

/** The control's initial text, from a value in API units. */
export function initial(field: Field): string | boolean | string[] {
  if (field.type === 'checkbox') return Boolean(field.value);
  if (field.type === 'multi') return Array.isArray(field.value) ? field.value : [];
  if (field.value === null || field.value === undefined) return '';
  if (field.type === 'money') return (Number(field.value) / 100).toFixed(2);
  if (field.type === 'datetime') {
    const date = new Date(String(field.value));
    return new Date(date.getTime() - date.getTimezoneOffset() * 60_000).toISOString().slice(0, 16);
  }
  return String(field.value);
}

/** Converts control state to the API's JSON; blank optional fields are left out. */
export function toValues(fields: Field[], state: Record<string, string | boolean | string[]>): Values {
  const out: Values = {};
  for (const field of fields) {
    const raw = state[field.name];
    if (field.type === 'checkbox' || field.type === 'multi') {
      out[field.name] = raw;
      continue;
    }
    const text = String(raw ?? '').trim();
    if (!text) continue;
    if (field.type === 'number') out[field.name] = Number(text);
    else if (field.type === 'money') out[field.name] = Math.round(Number(text) * 100);
    else if (field.type === 'datetime') out[field.name] = new Date(text).toISOString();
    else out[field.name] = field.type === 'password' ? String(raw) : text;
  }
  return out;
}
