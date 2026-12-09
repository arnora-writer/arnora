/**
 * Arnora Writer: the Publish workspace is a full-window `<dialog>`, so App.svelte's
 * "no menu commands behind a modal" rule used to swallow New Project, Close Project
 * and every other menu item while it was open. It now gives way: the command closes
 * the workspace (its edits save on close) and runs. While an export is being written
 * the workspace marks itself `aria-busy` and keeps blocking.
 */
export const PUBLISH_WORKSPACE = '[data-testid="publish-workspace"]';

/** True when `modal` is the Publish workspace and may close for a menu command. */
export function publishYields(modal: Element): boolean {
  return modal.matches(`${PUBLISH_WORKSPACE}:not([aria-busy="true"])`);
}

/** Whether a menu command should close an open Publish workspace before it runs. */
export function closesPublish(id: string): boolean {
  return id !== "publish";
}
