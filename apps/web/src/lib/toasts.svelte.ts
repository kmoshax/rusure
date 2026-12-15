const TOAST_MS = 3000;
const ERROR_TOAST_MS = 7000;

export interface Toast {
  id: number;
  message: string;
  isError: boolean;
}

export const toasts = $state<Toast[]>([]);
let nextId = 0;

export function toast(message: string, isError = false) {
  const id = nextId++;
  toasts.push({ id, message, isError });
  setTimeout(() => toasts.splice(toasts.findIndex((t) => t.id === id), 1), isError ? ERROR_TOAST_MS : TOAST_MS);
}
