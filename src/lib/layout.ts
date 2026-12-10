/**
 * Physical key layout of the Vulcan TKL, used to draw the keyboard preview.
 *
 * Positions and sizes are expressed in key units (1u = one standard key).
 * Each key carries the LED id the keyboard firmware uses for it.
 */

/** Layout ids, as reported by the keyboard firmware. */
export const KeyboardLayout = {
  US: 0,
  DE: 1,
  UK: 2,
  FR: 3,
  JP: 6,
} as const;
export type KeyboardLayout = (typeof KeyboardLayout)[keyof typeof KeyboardLayout];

export const LAYOUT_OPTIONS: { value: KeyboardLayout; label: string }[] = [
  { value: KeyboardLayout.FR, label: "AZERTY" },
  { value: KeyboardLayout.DE, label: "QWERTZ" },
  { value: KeyboardLayout.UK, label: "QWERTY UK" },
  { value: KeyboardLayout.US, label: "QWERTY US" },
];

/** Layout shown until the keyboard reports its own. */
export const FALLBACK_LAYOUT: KeyboardLayout = KeyboardLayout.US;

export interface Key {
  /** LED id used by the keyboard firmware. */
  id: number;
  label: string;
  x: number;
  y: number;
  width: number;
  height: number;
}

/** Vertical position of each row; the function row is set apart. */
const ROW_Y = [0, 1.3, 2.3, 3.3, 4.3, 5.3];

type KeySpec = [id: number, label: string];

/** Key labels that differ from the US layout. */
const LABEL_OVERRIDES: Partial<Record<KeyboardLayout, Record<number, string>>> = {
  [KeyboardLayout.FR]: {
    0x03: "@", 0x08: "&", 0x0e: "é", 0x15: '"', 0x1a: "'", 0x1f: "(", 0x24: "§", 0x29: "è",
    0x30: "!", 0x36: "ç", 0x3c: "à", 0x42: ")", 0x48: "-", 0x09: "A", 0x0f: "Z", 0x43: "^",
    0x49: "$", 0x0a: "Q", 0x3e: "M", 0x44: "ù", 0x4a: "`", 0x06: "<", 0x0b: "W", 0x2c: ",",
    0x33: ";", 0x39: ":", 0x3f: "=",
  },
  [KeyboardLayout.DE]: {
    0x03: "^", 0x42: "ß", 0x48: "´", 0x25: "Z", 0x0b: "Y", 0x43: "Ü", 0x49: "+", 0x3e: "Ö",
    0x44: "Ä", 0x4a: "#", 0x06: "<", 0x3f: "-",
  },
};

/** Groups of keys that can be filled with one color at once. */
export const ZONES = {
  letters: [
    0x09, 0x0f, 0x16, 0x1b, 0x20, 0x25, 0x2a, 0x31, 0x37, 0x3d, 0x0a, 0x10, 0x17, 0x1c,
    0x21, 0x26, 0x2b, 0x32, 0x38, 0x3e, 0x0b, 0x11, 0x18, 0x1d, 0x22, 0x27, 0x2c,
  ],
  functionRow: [0x02, 0x0d, 0x14, 0x19, 0x1e, 0x28, 0x2f, 0x35, 0x3b, 0x41, 0x47, 0x4d, 0x4f, 0x5c],
  navigation: [0x54, 0x58, 0x5d, 0x55, 0x59, 0x5e, 0x5a, 0x56, 0x5b, 0x5f],
} as const;
export type Zone = keyof typeof ZONES;

/** Builds the key list for a layout. Every layout except US uses the ISO shape. */
export function buildKeys(layout: KeyboardLayout): Key[] {
  const iso = layout !== KeyboardLayout.US;
  const keys: Key[] = [];
  const add = (id: number, label: string, x: number, row: number, width = 1, height = 1) =>
    keys.push({ id, label, x, y: ROW_Y[row], width, height });
  const addRow = (specs: KeySpec[], startX: number, row: number) =>
    specs.forEach(([id, label], i) => add(id, label, startX + i, row));

  // Function row
  add(0x02, "esc", 0, 0);
  addRow([[0x0d, "F1"], [0x14, "F2"], [0x19, "F3"], [0x1e, "F4"]], 2, 0);
  addRow([[0x28, "F5"], [0x2f, "F6"], [0x35, "F7"], [0x3b, "F8"]], 6.5, 0);
  addRow([[0x41, "F9"], [0x47, "F10"], [0x4d, "F11"], [0x4f, "F12"]], 11, 0);
  add(0x5c, "mute", 17.25, 0);

  // Number row
  addRow(
    [
      [0x03, "`"], [0x08, "1"], [0x0e, "2"], [0x15, "3"], [0x1a, "4"], [0x1f, "5"], [0x24, "6"],
      [0x29, "7"], [0x30, "8"], [0x36, "9"], [0x3c, "0"], [0x42, "-"], [0x48, "="],
    ],
    0,
    1,
  );
  add(0x50, "⌫", 13, 1, 2);
  addRow([[0x54, "ins"], [0x58, "home"], [0x5d, "pg↑"]], 15.25, 1);

  // Top letter row
  add(0x04, "tab", 0, 2, 1.5);
  addRow(
    [
      [0x09, "Q"], [0x0f, "W"], [0x16, "E"], [0x1b, "R"], [0x20, "T"], [0x25, "Y"], [0x2a, "U"],
      [0x31, "I"], [0x37, "O"], [0x3d, "P"], [0x43, "["], [0x49, "]"],
    ],
    1.5,
    2,
  );
  if (iso) add(0x52, "↵", 13.75, 2, 1.25, 2);
  else add(0x51, "\\", 13.5, 2, 1.5);
  addRow([[0x55, "del"], [0x59, "end"], [0x5e, "pg↓"]], 15.25, 2);

  // Home row
  add(0x05, "caps", 0, 3, 1.75);
  addRow(
    [
      [0x0a, "A"], [0x10, "S"], [0x17, "D"], [0x1c, "F"], [0x21, "G"], [0x26, "H"], [0x2b, "J"],
      [0x32, "K"], [0x38, "L"], [0x3e, ";"], [0x44, "'"],
    ],
    1.75,
    3,
  );
  if (iso) add(0x4a, "#", 12.75, 3);
  else add(0x52, "↵", 12.75, 3, 2.25);

  // Bottom letter row
  if (iso) {
    add(0x00, "⇧", 0, 4, 1.25);
    add(0x06, "\\", 1.25, 4);
  } else {
    add(0x00, "⇧", 0, 4, 2.25);
  }
  addRow(
    [
      [0x0b, "Z"], [0x11, "X"], [0x18, "C"], [0x1d, "V"], [0x22, "B"], [0x27, "N"], [0x2c, "M"],
      [0x33, ","], [0x39, "."], [0x3f, "/"],
    ],
    2.25,
    4,
  );
  add(0x4b, "⇧", 12.25, 4, 2.75);
  add(0x5a, "↑", 16.25, 4);

  // Modifier row
  add(0x01, "ctrl", 0, 5, 1.25);
  add(0x07, "⌘", 1.25, 5, 1.25);
  add(0x0c, "⌥", 2.5, 5, 1.25);
  add(0x23, "", 3.75, 5, 6.25);
  add(0x3a, "⌥", 10, 5, 1.25);
  add(0x40, "fn", 11.25, 5, 1.25);
  add(0x46, "☰", 12.5, 5, 1.25);
  add(0x4c, "ctrl", 13.75, 5, 1.25);
  addRow([[0x56, "←"], [0x5b, "↓"], [0x5f, "→"]], 15.25, 5);

  const overrides = LABEL_OVERRIDES[layout] ?? {};
  return keys.map((key) => ({ ...key, label: overrides[key.id] ?? key.label }));
}
