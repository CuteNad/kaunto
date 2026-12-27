package com.kaunto.app;

import android.app.NativeActivity;
import android.os.Build;
import android.os.Bundle;
import android.view.View;
import android.view.Window;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;

public class KauntoActivity extends NativeActivity {
    private int insetTop = 0;
    private int insetBottom = 0;
    private int insetLeft = 0;
    private int insetRight = 0;
    private volatile boolean darkTheme = true;
    private volatile boolean inSubView = false;
    private boolean backPending = false;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        applySystemBarAppearance();
        setupInsetsListener();
    }

    @Override
    protected void onResume() {
        super.onResume();
        applySystemBarAppearance();
        refreshInsets();
    }

    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (hasFocus) {
            applySystemBarAppearance();
            refreshInsets();
        }
    }

    public void setSystemTheme(int dark) {
        darkTheme = (dark != 0);
        runOnUiThread(this::applySystemBarAppearance);
    }

    private void applySystemBarAppearance() {
        Window w = getWindow();
        if (w == null) return;
        w.addFlags(WindowManager.LayoutParams.FLAG_DRAWS_SYSTEM_BAR_BACKGROUNDS);
        w.clearFlags(WindowManager.LayoutParams.FLAG_TRANSLUCENT_STATUS
                | WindowManager.LayoutParams.FLAG_TRANSLUCENT_NAVIGATION);

        int bg = darkTheme ? 0xFF11131A : 0xFFF6F8FC;
        w.setStatusBarColor(bg);
        w.setNavigationBarColor(bg);

        if (Build.VERSION.SDK_INT >= 28) {
            WindowManager.LayoutParams lp = w.getAttributes();
            lp.layoutInDisplayCutoutMode =
                    WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
            w.setAttributes(lp);
        }

        View decor = w.getDecorView();
        if (Build.VERSION.SDK_INT >= 30) {
            WindowInsetsController ctrl = w.getInsetsController();
            if (ctrl != null) {
                int mask = WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS
                        | WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS;
                ctrl.setSystemBarsAppearance(darkTheme ? 0 : mask, mask);
            }
        } else if (Build.VERSION.SDK_INT >= 23) {
            int flags = decor.getSystemUiVisibility();
            if (darkTheme) {
                flags &= ~View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR;
                if (Build.VERSION.SDK_INT >= 26) {
                    flags &= ~View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR;
                }
            } else {
                flags |= View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR;
                if (Build.VERSION.SDK_INT >= 26) {
                    flags |= View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR;
                }
            }
            decor.setSystemUiVisibility(flags);
        }
    }

    private void setupInsetsListener() {
        Window w = getWindow();
        if (w == null) return;
        final View decor = w.getDecorView();
        decor.setOnApplyWindowInsetsListener((v, insets) -> {
            updateInsetsFrom(insets);
            return v.onApplyWindowInsets(insets);
        });
        decor.post(() -> {
            decor.requestApplyInsets();
            updateInsetsFrom(decor.getRootWindowInsets());
        });
    }

    private void refreshInsets() {
        Window w = getWindow();
        if (w == null) return;
        View decor = w.getDecorView();
        if (decor != null) {
            updateInsetsFrom(decor.getRootWindowInsets());
        }
    }

    private void updateInsetsFrom(WindowInsets insets) {
        if (insets == null) return;
        int top, bottom, left, right;
        if (Build.VERSION.SDK_INT >= 30) {
            android.graphics.Insets ins = insets.getInsets(
                    WindowInsets.Type.systemBars()
                            | WindowInsets.Type.displayCutout()
                            | WindowInsets.Type.ime()
            );
            top = ins.top;
            bottom = ins.bottom;
            left = ins.left;
            right = ins.right;
        } else {
            top = insets.getSystemWindowInsetTop();
            bottom = insets.getSystemWindowInsetBottom();
            left = insets.getSystemWindowInsetLeft();
            right = insets.getSystemWindowInsetRight();
        }
        synchronized (this) {
            insetTop = top;
            insetBottom = bottom;
            insetLeft = left;
            insetRight = right;
        }
    }

    public long getSafeInsetsPacked() {
        refreshInsets();
        synchronized (this) {
            int top = insetTop;
            if (top == 0) {
                int resId = getResources().getIdentifier("status_bar_height", "dimen", "android");
                if (resId > 0) {
                    top = getResources().getDimensionPixelSize(resId);
                }
            }
            long t = Math.max(0, Math.min(0xFFFF, top));
            long b = Math.max(0, Math.min(0xFFFF, insetBottom));
            long l = Math.max(0, Math.min(0xFFFF, insetLeft));
            long r = Math.max(0, Math.min(0xFFFF, insetRight));
            return (t << 48) | (b << 32) | (l << 16) | r;
        }
    }

    public void setInSubView(int active) {
        inSubView = (active != 0);
    }

    public synchronized int consumeBackPressed() {
        int v = backPending ? 1 : 0;
        backPending = false;
        return v;
    }

    public void moveAppToBack() {
        runOnUiThread(() -> moveTaskToBack(true));
    }

    @Override
    @SuppressWarnings("deprecation")
    public void onBackPressed() {
        if (inSubView) {
            synchronized (this) {
                backPending = true;
            }
            return;
        }
        moveTaskToBack(true);
    }
}
