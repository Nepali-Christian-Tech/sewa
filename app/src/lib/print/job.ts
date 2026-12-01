// Handing a print job to the print page (task 2b-03). The page that wants
// to print keeps the sheets on this device (IndexedDB `meta`) and opens
// print.html in a new tab, which reads them. Nothing goes over the
// network, and printing never touches the operator screen.
//
// Browsers block a new tab that is not opened straight from a click, so
// the tab is opened first and the job saved after; the tab carries the
// job's id and waits a moment for it.
import { get, put } from '../db/db';
import type { PrintJob } from './sheet';

const JOB_KEY = 'print.job';

interface StoredJob {
  id: string;
  job: PrintJob;
}

/**
 * Opens the print page for `build()`'s sheets. Call it from a click.
 * `build` may take a moment (reading songs); the tab is already open.
 * Returns false if the browser blocked the new tab.
 */
export async function openPrint(build: () => PrintJob | Promise<PrintJob>): Promise<boolean> {
  const id = Math.random().toString(36).slice(2, 10);
  const tab = window.open(`${import.meta.env.BASE_URL}print.html#job=${id}`, '_blank');
  if (!tab) return false;
  await put('meta', { id, job: await build() } satisfies StoredJob, JOB_KEY);
  return true;
}

/**
 * The job with this id, waiting up to `waitMs` for the opener to save it.
 * The id `last` gives the last job opened on this device, whatever its id
 * (print.html#job=last: the same sheets again).
 */
export async function loadPrintJob(id: string, waitMs = 5000): Promise<PrintJob | null> {
  const started = Date.now();
  for (;;) {
    const stored = await get<StoredJob>('meta', JOB_KEY).catch(() => undefined);
    if (stored && (stored.id === id || id === 'last')) return stored.job;
    if (Date.now() - started > waitMs) return null;
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
}
