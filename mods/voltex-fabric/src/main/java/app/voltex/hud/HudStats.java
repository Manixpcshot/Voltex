package app.voltex.hud;

import java.util.ArrayDeque;
import java.util.Deque;

/** Click counter for the CPS readout. Fed by the mouse mixin. */
public final class HudStats {
    private static final long WINDOW_MS = 1000L;
    private static final Deque<Long> CLICKS = new ArrayDeque<>();

    private HudStats() {
    }

    public static synchronized void recordClick() {
        CLICKS.addLast(System.currentTimeMillis());
    }

    /** Clicks in the last second. */
    public static synchronized int cps() {
        long now = System.currentTimeMillis();
        while (!CLICKS.isEmpty() && now - CLICKS.peekFirst() > WINDOW_MS) {
            CLICKS.pollFirst();
        }
        return CLICKS.size();
    }
}
