export function restoreTerminalFocusAfterOverlayClose(
  overlayId: string | undefined,
  focusActiveTerminal: () => void,
): boolean {
  if (overlayId !== "ov-pair") return false;
  focusActiveTerminal();
  return true;
}

export function isCurrentPairingRender(
  sequence: number,
  latestSequence: number,
  tabId: string,
  activeTabId: string | null,
  visible: boolean,
): boolean {
  return sequence === latestSequence && tabId === activeTabId && visible;
}
