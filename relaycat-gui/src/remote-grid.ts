export const MAX_REMOTE_GRID_COLS = 4_096;
export const MAX_REMOTE_GRID_ROWS = 4_096;
export const MAX_REMOTE_GRID_CELLS = 262_144;

export function isValidRemoteGrid(cols: number, rows: number): boolean {
  return Number.isInteger(cols) && Number.isInteger(rows) &&
    cols > 0 && cols <= MAX_REMOTE_GRID_COLS &&
    rows > 0 && rows <= MAX_REMOTE_GRID_ROWS && cols * rows <= MAX_REMOTE_GRID_CELLS;
}
