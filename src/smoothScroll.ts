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
/**
 * Time constant of the glide, in milliseconds. The position closes about 63%
 * of the remaining distance every TAU ms, so the feel is the same on 60 Hz
 * and 144 Hz screens (a fixed per-frame step was faster on high-refresh ones).
 */
const TAU = 110;
/** Stop gliding once this close to the target (px). */
const SNAP = 0.5;

interface Glide {
  target: number;
  frame: number | null;
  last: number;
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

function step(el: HTMLElement, now: number) {
  const glide = glides.get(el);
  if (!glide) {
    return;
  }
  const dt = Math.min(64, Math.max(0, now - glide.last));
  glide.last = now;
  const current = el.scrollTop;
  const diff = glide.target - current;
  if (Math.abs(diff) < SNAP) {
    el.scrollTop = glide.target;
    glide.frame = null;
    return;
  }
  // Frame-rate independent exponential approach.
  const k = 1 - Math.exp(-dt / TAU);
  el.scrollTop = current + diff * k;
  glide.frame = requestAnimationFrame((t) => step(el, t));
}

function startGlide(el: HTMLElement, glide: Glide) {
  glide.last = performance.now();
  glide.frame = requestAnimationFrame((t) => step(el, t));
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
    glide = { target: el.scrollTop, frame: null, last: 0 };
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
    startGlide(el, glide);
  }
}

/** Installs the wheel handler. Returns a cleanup function. */
export function installSmoothScroll(): () => void {
  window.addEventListener("wheel", onWheel, { passive: false });
  return () => window.removeEventListener("wheel", onWheel);
}
