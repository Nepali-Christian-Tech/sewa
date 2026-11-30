// Saving a file the app made (export, backup) to the user's downloads.
// Nothing is uploaded: the file is made in the browser and handed over
// through a temporary object URL.
export function downloadFile(name: string, data: Blob): void {
  const link = document.createElement('a');
  link.href = URL.createObjectURL(data);
  link.download = name;
  document.body.append(link);
  link.click();
  link.remove();
  // Some browsers start the download a moment later; keep the URL until then.
  setTimeout(() => URL.revokeObjectURL(link.href), 10_000);
}
