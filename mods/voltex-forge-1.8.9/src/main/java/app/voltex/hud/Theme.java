package app.voltex.hud;

/**
 * Colour themes. Each row: accent, panel, text, muted, secondary. The secondary
 * colour is the second stop of every gradient (bars, wordmark, glows), so each
 * theme reads as a two-colour brand, not a flat one.
 */
final class Theme {
    static final String[] NAMES = {"Violet", "Light", "Amber", "Pink", "Emerald", "Ocean"};

    private static final int[][] PALETTE = {
            {0xFF8B5CF6, 0xFF0D0A1C, 0xFFF5F3FF, 0xFFA1A1C2, 0xFF22D3EE},
            {0xFF7C3AED, 0xFFF4F4F8, 0xFF111827, 0xFF64748B, 0xFF0EA5E9},
            {0xFFF59E0B, 0xFF181104, 0xFFFFF7E6, 0xFFB8A98A, 0xFFF97316},
            {0xFFEC4899, 0xFF1B0914, 0xFFFDF2F8, 0xFFB99AAE, 0xFFA855F7},
            {0xFF10B981, 0xFF05140D, 0xFFECFDF5, 0xFF9DB8AA, 0xFF2DD4BF},
            {0xFF0EA5E9, 0xFF051220, 0xFFF0F9FF, 0xFF94A3B8, 0xFF6366F1},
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

    static int secondary() {
        return current()[4];
    }
}
