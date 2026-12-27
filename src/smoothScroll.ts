/**
 * Eased mouse-wheel scrolling for the main content area.
 *
 * Wheel steps add to a target position, and a short animation moves the
 * scroller toward it, so a flick glides instead of jumping. Only the nearest
 * scrollable ancestor `.content` is handled. Other scrollers (dropdowns,
 * text areas) keep their native behaviour. Off in Lite mode and when the
 * system asks for reduced motion.
 */

const SCROLLER = ".content";
const EASE = 0.16;

interface Glide {
  target: number;
  frame: number | null;
}

const glides = new WeakMap<HTMLElement, Glide>();

function enabled(): boolean {
  const root = document.documentElement;
  if (root.dataset.scroll !== "smooth" || root.dataset.perf === "lite") {
    return false;
  }
  return !window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

function scrollerFor(target: EventTarget | null): HTMLElement | null {
  let node = target instanceof HTMLElement ? target : null;
  while (node) {
    if (node.matches(SCROLLER)) {
      return node.scrollHeight > node.clientHeight ? node : null;
    }
    const style = getComputedStyle(node);
    const canScroll = /(auto|scroll)/.test(style.overflowY) && node.scrollHeight > node.clientHeight;
    if (canScroll) {
      return null; // a nested scroller owns this wheel event
    }
    node = node.parentElement;
  }
  return null;
}

function step(el: HTMLElement) {
  const glide = glides.get(el);
  if (!glide) {
    return;
  }
  const current = el.scrollTop;
  const diff = glide.target - current;
  if (Math.abs(diff) < 0.5) {
    el.scrollTop = glide.target;
    glide.frame = null;
    return;
  }
  el.scrollTop = current + diff * EASE;
  glide.frame = requestAnimationFrame(() => step(el));
}

function onWheel(event: WheelEvent) {
  if (event.ctrlKey || !enabled()) {
    return;
  }
  const el = scrollerFor(event.target);
  if (!el) {
    return;
  }
  event.preventDefault();
  let glide = glides.get(el);
  if (!glide) {
    glide = { target: el.scrollTop, frame: null };
    glides.set(el, glide);
  }
  // Keep the glide in sync if the user moved the scrollbar meanwhile.
  if (glide.frame === null) {
    glide.target = el.scrollTop;
  }
  // Convert the wheel delta to pixels; line and page modes come from some mice and Firefox.
  const unit = event.deltaMode === WheelEvent.DOM_DELTA_LINE ? 18 : event.deltaMode === WheelEvent.DOM_DELTA_PAGE ? el.clientHeight : 1;
  const max = el.scrollHeight - el.clientHeight;
  glide.target = Math.max(0, Math.min(max, glide.target + event.deltaY * unit));
  if (glide.frame === null) {
    glide.frame = requestAnimationFrame(() => step(el));
  }
}

/** Installs the wheel handler. Returns a cleanup function. */
export function installSmoothScroll(): () => void {
  window.addEventListener("wheel", onWheel, { passive: false });
  return () => window.removeEventListener("wheel", onWheel);
}
