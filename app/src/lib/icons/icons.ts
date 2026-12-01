// The app's icon set (task 1d-03, docs/DESIGN.md section 1 "Icons").
// Stroke icons on a 24×24 grid, drawn with `currentColor`, so they take the
// text colour of the button they sit in. Each icon is one SVG path; circles
// are written as two arcs. No icon font and no library: the whole set is a
// few hundred bytes compressed.
//
// An icon never stands alone as the only name of a control: the control
// also has visible text, or an aria-label and a title (shown on hover).

export const ICONS = {
  sun: 'M12 8a4 4 0 1 0 0 8a4 4 0 1 0 0-8ZM12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4',
  moon: 'M20 14.5A8 8 0 0 1 9.5 4a8 8 0 1 0 10.5 10.5Z',
  focus:'M3 8V5a2 2 0 0 1 2-2h3M16 3h3a2 2 0 0 1 2 2v3M21 16v3a2 2 0 0 1-2 2h-3M8 21H5a2 2 0 0 1-2-2v-3',
  globe: 'M12 2a10 10 0 1 0 0 20a10 10 0 1 0 0-20ZM2 12h20M12 2a15 15 0 0 1 0 20M12 2a15 15 0 0 0 0 20',
  phone: 'M9 2h6a2 2 0 0 1 2 2v16a2 2 0 0 1-2 2H9a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2ZM11 18h2',
  checklist: 'M9 11l3 3 8-8M20 12v6a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h9',
  music: 'M9 18V5l12-2v13M6 15a3 3 0 1 0 0 6a3 3 0 1 0 0-6ZM18 13a3 3 0 1 0 0 6a3 3 0 1 0 0-6Z',
  download: 'M12 3v12M7 10l5 5 5-5M4 21h16',
  user: 'M12 4a4 4 0 1 0 0 8a4 4 0 1 0 0-8ZM4 21a8 8 0 0 1 16 0',
  help: 'M12 2a10 10 0 1 0 0 20a10 10 0 1 0 0-20ZM9.1 9a3 3 0 0 1 5.8 1c0 2-3 3-3 3M12 17h.01',
  keyboard: 'M4 6h16a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2ZM6 10h.01M10 10h.01M14 10h.01M18 10h.01M7 14h10',
  install: 'M12 3v10M7 8l5 5 5-5M5 17h14a1 1 0 0 1 1 1v2a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1v-2a1 1 0 0 1 1-1Z',
  settings: 'M4 6h9M17 6h3M4 12h3M11 12h9M4 18h11M19 18h1M15 4v4M9 10v4M17 16v4',
  screenFront: 'M5 4h14a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2ZM8 21h8M12 17v4M12 13V8M9.5 10.5 12 8l2.5 2.5',
  screenClose: 'M5 4h14a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2ZM8 21h8M12 17v4M9.5 8l5 5M14.5 8l-5 5',
  collapse: 'M6 6l6 6-6 6M13 6l6 6-6 6',
  expand: 'M18 6l-6 6 6 6M11 6l-6 6 6 6',
  next: 'M9 6l6 6-6 6',
  back: 'M15 6l-6 6 6 6',
  clearText: 'M3 3l18 18M10.6 6.1A9.8 9.8 0 0 1 12 6c5 0 9 6 9 6a17 17 0 0 1-2.2 2.8M6.6 6.6C4.2 8.2 3 12 3 12s4 6 9 6c1.4 0 2.7-.4 3.8-1',
  black: 'M5 4h14a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2ZM8 21h8M12 17v4M7 8h10M7 11h10M7 14h10',
  image: 'M5 4h14a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1ZM4 16l5-5 4 4 3-3 4 4M15 8h.01',
  message: 'M5 5h14a1 1 0 0 1 1 1v10a1 1 0 0 1-1 1H9l-5 4V6a1 1 0 0 1 1-1Z',
  share: 'M4 12v7a1 1 0 0 0 1 1h14a1 1 0 0 0 1-1v-7M12 3v12M8 7l4-4 4 4',
  // Song list (task 1d-07).
  check: 'M5 12.5l4.5 4.5L19 7.5',
  clock: 'M12 4a8 8 0 1 0 0 16a8 8 0 1 0 0-16ZM12 8v4l3 2',
  plus: 'M12 5v14M5 12h14',
  video: 'M4 5h16a1 1 0 0 1 1 1v12a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1ZM10 9v6l5-3Z',
  close: 'M6 6l12 12M18 6L6 18',
  search: 'M11 4a7 7 0 1 0 0 14a7 7 0 1 0 0-14ZM20 20l-3.5-3.5',
} as const;

export type IconName = keyof typeof ICONS;
