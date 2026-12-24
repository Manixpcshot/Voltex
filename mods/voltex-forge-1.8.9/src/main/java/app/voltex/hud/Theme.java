package app.voltex.hud;

/** Colour themes. Palette matches the launcher's themes. Each row: accent, panel, text, muted. */
final class Theme {
    static final String[] NAMES = {"Violet", "Light", "Amber", "Pink", "Emerald", "Ocean"};

    private static final int[][] PALETTE = {
            {0xFF8B5CF6, 0xFF0F0B1E, 0xFFF5F3FF, 0xFF9CA3AF},
            {0xFF7C3AED, 0xFFF5F5F7, 0xFF111827, 0xFF6B7280},
            {0xFFF59E0B, 0xFF1A1305, 0xFFFFF7E6, 0xFFA8A29E},
            {0xFFEC4899, 0xFF1F0A16, 0xFFFDF2F8, 0xFFA8A29E},
            {0xFF10B981, 0xFF06160F, 0xFFECFDF5, 0xFF9CA3AF},
            {0xFF0EA5E9, 0xFF061320, 0xFFF0F9FF, 0xFF94A3B8},
    };

    private Theme() {
    }

    static int[] current() {
        return PALETTE[HudConfig.get().theme];
    }

    static int panelOf(int i) {
        return PALETTE[i][1];
    }

    static int accentOf(int i) {
        return PALETTE[i][0];
    }

    static int accent() {
        return current()[0];
    }

    static int panel() {
        return current()[1];
    }

    static int text() {
        return current()[2];
    }

    static int muted() {
        return current()[3];
    }

    /** Panel colour with the user's opacity applied (used by the HUD background). */
    static int panelWithOpacity() {
        int alpha = Math.round(HudConfig.get().opacity * 255f / 100f);
        return (alpha << 24) | (panel() & 0xFFFFFF);
    }
}
