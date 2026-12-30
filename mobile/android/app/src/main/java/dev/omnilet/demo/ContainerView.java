package dev.omnilet.demo;

import android.app.AlertDialog;
import android.content.Context;
import android.content.pm.ApplicationInfo;
import android.content.res.AssetManager;
import android.graphics.Bitmap;
import android.graphics.drawable.GradientDrawable;
import android.net.Uri;
import android.os.Handler;
import android.os.Looper;
import android.text.Editable;
import android.text.TextWatcher;
import android.util.Log;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.MotionEvent;
import android.view.View;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputMethodManager;
import android.webkit.ConsoleMessage;
import android.webkit.JavascriptInterface;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceError;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.EditText;
import android.widget.FrameLayout;
import android.widget.ImageView;
import android.widget.TextView;

import org.json.JSONObject;

import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

public class ContainerView extends FrameLayout {
    static final String TAG = "OmniLetDemo";
    static final String VIRTUAL_HOST = "appassets.androidplatform.net";
    static final int EVENT_READY = 1;
    static final int EVENT_FRAME = 6;

    private final WebView webView;
    private final ImageView nativeView;
    private final EditText hmiInput;
    private final Handler mainHandler = new Handler(Looper.getMainLooper());
    private final List<String> pendingFrames = new ArrayList<>();
    private volatile long handle = 0L;
    private volatile String packageRoot = null;
    private boolean pageReady = false;
    private static final String[] SECTION_TITLES = {
            "Layout", "Text", "Buttons", "Lists", "State", "Input", "Updates"
    };
    private final float density;
    private final TextView brandView;
    private final TextView nativeButton;
    private final TextView webButton;
    private final TextView moreButton;
    private final TextView[] sectionButtons = new TextView[SECTION_TITLES.length];
    private final View navBackground;
    private int selectedSection = 0;
    private boolean galleryShellEnabled = false;
    private boolean layoutTablet = false;
    private boolean layoutShort = false;
    private long hmiHandle = 0L;
    private int hmiViewportWidth = 0;
    private int hmiViewportHeight = 0;
    private boolean hmiAvailable = false;
    private String hmiRoot = null;
    private boolean nativeMode = false;
    private boolean hmiInputFocused = false;
    private boolean syncingHmiInput = false;

    public ContainerView(Context context) {
        super(context);
        webView = new WebView(context);
        boolean debuggable = (context.getApplicationInfo().flags & ApplicationInfo.FLAG_DEBUGGABLE) != 0;
        WebView.setWebContentsDebuggingEnabled(debuggable);
        WebSettings settings = webView.getSettings();
        settings.setJavaScriptEnabled(true);
        settings.setAllowFileAccess(false);
        settings.setAllowContentAccess(false);
        settings.setDomStorageEnabled(true);
        settings.setUseWideViewPort(true);
        settings.setLoadWithOverviewMode(false);
        settings.setSupportZoom(false);
        settings.setBuiltInZoomControls(false);
        settings.setDisplayZoomControls(false);
        settings.setTextZoom(100);
        webView.addJavascriptInterface(new Bridge(), "OmniLetBridge");
        webView.setWebViewClient(new ContainerWebViewClient());
        webView.setWebChromeClient(new WebChromeClient() {
            @Override
            public boolean onConsoleMessage(ConsoleMessage message) {
                Log.i(TAG, "console " + message.message() + " @" + message.sourceId() + ":" + message.lineNumber());
                return true;
            }
        });
        addView(webView);
        nativeView = new ImageView(context);
        nativeView.setScaleType(ImageView.ScaleType.FIT_CENTER);
        nativeView.setVisibility(GONE);
        nativeView.setOnTouchListener(new View.OnTouchListener() {
            @Override
            public boolean onTouch(View v, MotionEvent event) {
                if (event.getAction() == MotionEvent.ACTION_UP) {
                    handleNativeTouch(event.getX(), event.getY());
                }
                return true;
            }
        });
        addView(nativeView);
        hmiInput = new EditText(context);
        hmiInput.setBackground(null);
        hmiInput.setTextColor(0x00000000);
        hmiInput.setHintTextColor(0x00000000);
        hmiInput.setCursorVisible(false);
        hmiInput.setAlpha(0.01f);
        hmiInput.setSingleLine(true);
        hmiInput.setImeOptions(EditorInfo.IME_ACTION_DONE);
        hmiInput.setPadding(0, 0, 0, 0);
        hmiInput.addTextChangedListener(new TextWatcher() {
            @Override
            public void beforeTextChanged(CharSequence s, int start, int count, int after) {}

            @Override
            public void onTextChanged(CharSequence s, int start, int before, int count) {
                if (syncingHmiInput || !hmiInputFocused || hmiHandle == 0L) {
                    return;
                }
                if (before > 0) {
                    for (int i = 0; i < before; i++) {
                        OmniLetJni.nativeHmiBackspace(hmiHandle);
                    }
                }
                if (count > 0) {
                    String inserted = s.subSequence(start, start + count).toString();
                    if (!inserted.isEmpty()) {
                        OmniLetJni.nativeHmiInsertText(hmiHandle, inserted);
                    }
                }
                renderNativeFrame();
            }

            @Override
            public void afterTextChanged(Editable s) {}
        });
        hmiInput.setOnEditorActionListener((v, actionId, event) -> {
            if (hmiInputFocused && hmiHandle != 0L) {
                OmniLetJni.nativeHmiConfirm(hmiHandle);
                renderNativeFrame();
            }
            return true;
        });
        hmiInput.setOnFocusChangeListener((v, hasFocus) -> {
            if (!hasFocus && hmiInputFocused && !syncingHmiInput && hmiHandle != 0L) {
                hmiInputFocused = false;
                OmniLetJni.nativeHmiBlur(hmiHandle);
                renderNativeFrame();
            }
        });
        addView(hmiInput);
        density = context.getResources().getDisplayMetrics().density;
        navBackground = new View(context);
        navBackground.setVisibility(GONE);
        addView(navBackground);
        brandView = new TextView(context);
        brandView.setText("HMI Gallery");
        brandView.setTextColor(0xFFFFFFFF);
        brandView.setTextSize(TypedValue.COMPLEX_UNIT_SP, 15);
        brandView.setGravity(Gravity.CENTER_VERTICAL);
        brandView.setSingleLine(true);
        brandView.setIncludeFontPadding(false);
        brandView.setVisibility(GONE);
        addView(brandView);
        nativeButton = makeShellButton("Native", new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                switchMode(true);
            }
        });
        webButton = makeShellButton("Web", new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                switchMode(false);
            }
        });
        moreButton = makeShellButton("⋯", new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                showGalleryInfo();
            }
        });
        for (int i = 0; i < SECTION_TITLES.length; i++) {
            final int index = i;
            TextView button = makeShellButton(SECTION_TITLES[i], new View.OnClickListener() {
                @Override
                public void onClick(View v) {
                    selectSection(index);
                }
            });
            sectionButtons[i] = button;
        }
    }

    private float dp(float value) {
        return value * density;
    }

    private TextView makeShellButton(String label, View.OnClickListener listener) {
        TextView view = new TextView(getContext());
        view.setText(label);
        view.setGravity(Gravity.CENTER);
        view.setSingleLine(true);
        view.setIncludeFontPadding(false);
        view.setPadding(0, 0, 0, 0);
        if (listener != null) {
            view.setOnClickListener(listener);
        }
        view.setVisibility(GONE);
        addView(view);
        return view;
    }

    private void stylePill(TextView view, int background, int textColor, float fontSizeSp, boolean active) {
        GradientDrawable shape = new GradientDrawable();
        shape.setColor(background);
        shape.setCornerRadius(dp(8));
        view.setBackground(shape);
        view.setTextColor(textColor);
        view.setTextSize(TypedValue.COMPLEX_UNIT_SP, fontSizeSp);
        view.setTypeface(null, active ? android.graphics.Typeface.BOLD : android.graphics.Typeface.NORMAL);
    }

    private void enableGalleryShell() {
        galleryShellEnabled = true;
        setBackgroundColor(0xFF111827);
        navBackground.setVisibility(VISIBLE);
        brandView.setVisibility(VISIBLE);
        nativeButton.setVisibility(VISIBLE);
        webButton.setVisibility(VISIBLE);
        moreButton.setVisibility(VISIBLE);
        for (TextView button : sectionButtons) {
            button.setVisibility(VISIBLE);
        }
        GradientDrawable moreShape = new GradientDrawable();
        moreShape.setColor(0xFF374151);
        moreShape.setCornerRadius(dp(15));
        moreButton.setBackground(moreShape);
        moreButton.setTextColor(0xFFFFFFFF);
        moreButton.setTextSize(TypedValue.COMPLEX_UNIT_SP, 18);
        GradientDrawable webShape = new GradientDrawable();
        webShape.setColor(0xFF2563EB);
        webShape.setCornerRadius(dp(8));
        webButton.setBackground(webShape);
        webButton.setTextColor(0xFFFFFFFF);
        webButton.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13);
        GradientDrawable nativeShape = new GradientDrawable();
        nativeShape.setColor(0xFF374151);
        nativeShape.setCornerRadius(dp(8));
        nativeButton.setBackground(nativeShape);
        nativeButton.setTextColor(0x73FFFFFF);
        nativeButton.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13);
        updateModeButtonStyles();
        requestLayout();
    }

    private void updateModeButtonStyles() {
        GradientDrawable nativeShape = new GradientDrawable();
        nativeShape.setColor(nativeMode ? 0xFF2563EB : 0xFF374151);
        nativeShape.setCornerRadius(dp(8));
        nativeButton.setBackground(nativeShape);
        nativeButton.setTextColor(nativeMode || hmiAvailable ? 0xFFFFFFFF : 0x73FFFFFF);
        GradientDrawable webShape = new GradientDrawable();
        webShape.setColor(nativeMode ? 0xFF374151 : 0xFF2563EB);
        webShape.setCornerRadius(dp(8));
        webButton.setBackground(webShape);
        webButton.setTextColor(0xFFFFFFFF);
    }

    private int logicalNativeWidth() {
        int width = nativeView.getWidth();
        return width > 0 ? Math.max(64, Math.round(width / density)) : 1024;
    }

    private int logicalNativeHeight() {
        int height = nativeView.getHeight();
        return height > 0 ? Math.max(64, Math.round(height / density)) : 712;
    }

    private boolean ensureNativeSession() {
        if (hmiHandle != 0L) {
            return true;
        }
        if (hmiRoot == null) {
            return false;
        }
        int width = logicalNativeWidth();
        int height = logicalNativeHeight();
        hmiHandle = OmniLetJni.nativeHmiCreate(hmiRoot, width, height, density);
        if (hmiHandle != 0L) {
            hmiViewportWidth = width;
            hmiViewportHeight = height;
        }
        Log.i(TAG, "hmiCreate handle=" + hmiHandle + " root=" + hmiRoot
                + " viewport=" + width + "x" + height);
        return hmiHandle != 0L;
    }

    private boolean renderNativeFrame() {
        if (hmiHandle == 0L) {
            return false;
        }
        long started = System.nanoTime();
        byte[] rgba = OmniLetJni.nativeHmiRender(hmiHandle);
        int width = OmniLetJni.nativeHmiWidth(hmiHandle);
        int height = OmniLetJni.nativeHmiHeight(hmiHandle);
        if (rgba == null || width <= 0 || height <= 0 || rgba.length < width * height * 4) {
            Log.w(TAG, "hmi frame unavailable len=" + (rgba == null ? -1 : rgba.length));
            return false;
        }
        // shortcut: fresh Bitmap per frame; reuse/recycle or GPU presentation before real-device performance acceptance.
        Bitmap bitmap = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888);
        bitmap.copyPixelsFromBuffer(ByteBuffer.wrap(rgba));
        nativeView.setImageBitmap(bitmap);
        long elapsedMs = (System.nanoTime() - started) / 1_000_000L;
        Log.i(TAG, "hmiFrame " + width + "x" + height + " bytes=" + rgba.length + " ms=" + elapsedMs);
        return true;
    }

    private void handleNativeTouch(float viewX, float viewY) {
        if (hmiHandle == 0L) {
            return;
        }
        int width = hmiViewportWidth;
        int height = hmiViewportHeight;
        int viewWidth = nativeView.getWidth();
        int viewHeight = nativeView.getHeight();
        if (width <= 0 || height <= 0 || viewWidth <= 0 || viewHeight <= 0) {
            return;
        }
        float scale = Math.min(viewWidth / (float) width, viewHeight / (float) height);
        float drawWidth = width * scale;
        float drawHeight = height * scale;
        float offsetX = (viewWidth - drawWidth) / 2f;
        float offsetY = (viewHeight - drawHeight) / 2f;
        float frameX = (viewX - offsetX) / scale;
        float frameY = (viewY - offsetY) / scale;
        if (frameX < 0 || frameY < 0 || frameX >= width || frameY >= height) {
            return;
        }
        int focused = OmniLetJni.nativeHmiPointerTap(hmiHandle, frameX, frameY);
        Log.i(TAG, "hmiTap frame=" + frameX + "," + frameY + " focused=" + focused);
        renderNativeFrame();
        if (focused != 0) {
            showHmiInput();
        } else {
            hideHmiInput();
        }
        int section = OmniLetJni.nativeHmiSelectedSection(hmiHandle);
        if (section >= 0 && section != selectedSection) {
            selectedSection = section;
            updateSectionStyles(layoutTablet, layoutShort);
        }
    }

    private void showHmiInput() {
        if (hmiHandle == 0L) {
            return;
        }
        String value = OmniLetJni.nativeHmiInputValue(hmiHandle);
        int caret = OmniLetJni.nativeHmiInputCaret(hmiHandle);
        syncingHmiInput = true;
        hmiInput.setText(value == null ? "" : value);
        int length = hmiInput.getText().length();
        if (caret >= 0) {
            hmiInput.setSelection(Math.min(caret, length));
        } else {
            hmiInput.setSelection(length);
        }
        syncingHmiInput = false;
        hmiInputFocused = true;
        hmiInput.requestFocus();
        InputMethodManager imm =
                (InputMethodManager) getContext().getSystemService(Context.INPUT_METHOD_SERVICE);
        if (imm != null) {
            imm.showSoftInput(hmiInput, InputMethodManager.SHOW_IMPLICIT);
        }
        Log.i(TAG, "hmi input focused value=" + (value == null ? "null" : value) + " caret=" + caret);
    }

    private void hideHmiInput() {
        if (!hmiInputFocused) {
            return;
        }
        hmiInputFocused = false;
        syncingHmiInput = true;
        hmiInput.clearFocus();
        syncingHmiInput = false;
        InputMethodManager imm =
                (InputMethodManager) getContext().getSystemService(Context.INPUT_METHOD_SERVICE);
        if (imm != null) {
            imm.hideSoftInputFromWindow(hmiInput.getWindowToken(), 0);
        }
    }

    private void showNativeError() {
        new AlertDialog.Builder(getContext())
                .setTitle("Native unavailable")
                .setMessage("Native HMI session or frame could not be loaded; staying on Web.")
                .setPositiveButton("OK", null)
                .show();
    }

    private void switchMode(boolean wantNative) {
        if (wantNative && !hmiAvailable) {
            showGalleryInfo();
            return;
        }
        if (!galleryShellEnabled || nativeMode == wantNative) {
            return;
        }
        if (!wantNative) {
            hideHmiInput();
        }
        if (wantNative) {
            if (!ensureNativeSession()) {
                Log.w(TAG, "hmi session unavailable; staying on web");
                showNativeError();
                return;
            }
            OmniLetJni.nativeHmiTapSection(hmiHandle, selectedSection);
            if (!renderNativeFrame()) {
                long failed = hmiHandle;
                hmiHandle = 0L;
                OmniLetJni.nativeHmiDestroy(failed);
                Log.w(TAG, "hmi frame unavailable; staying on web");
                showNativeError();
                return;
            }
        }
        nativeMode = wantNative;
        webView.setVisibility(nativeMode ? GONE : VISIBLE);
        nativeView.setVisibility(nativeMode ? VISIBLE : GONE);
        updateModeButtonStyles();
        if (!nativeMode && pageReady) {
            selectSection(selectedSection);
        }
        Log.i(TAG, "mode=" + (nativeMode ? "native" : "web") + " hmiHandle=" + hmiHandle);
    }

    private void detectGalleryPackage(String pkg) {
        try (InputStream in = new FileInputStream(new File(pkg, "manifest.json"))) {
            String manifest = new String(readAllBytes(in), StandardCharsets.UTF_8);
            JSONObject obj = new JSONObject(manifest);
            if ("dev.omnilet.gallery".equals(obj.optString("appId", ""))) {
                enableGalleryShell();
            }
        } catch (Exception err) {
            Log.w(TAG, "gallery manifest check skipped: " + err);
        }
    }

    private void updateSectionStyles(boolean tablet, boolean shortMode) {
        if (!galleryShellEnabled) {
            return;
        }
        for (int i = 0; i < sectionButtons.length; i++) {
            boolean active = i == selectedSection;
            if (tablet) {
                stylePill(sectionButtons[i], active ? 0xFF2563EB : 0xFF374151, 0xFFFFFFFF, 14, active);
            } else {
                stylePill(sectionButtons[i],
                        active ? 0xFF2563EB : 0xFFE5E7EB,
                        active ? 0xFFFFFFFF : 0xFF111827,
                        shortMode ? 12 : 13,
                        active);
            }
        }
    }

    private void selectSection(int index) {
        if (index < 0 || index >= SECTION_TITLES.length) {
            return;
        }
        selectedSection = index;
        updateSectionStyles(layoutTablet, layoutShort);
        if (!galleryShellEnabled) {
            return;
        }
        if (nativeMode) {
            if (ensureNativeSession()) {
                OmniLetJni.nativeHmiTapSection(hmiHandle, index);
                renderNativeFrame();
            }
            return;
        }
        if (!pageReady) {
            return;
        }
        String label = JSONObject.quote(SECTION_TITLES[index]);
        String js = "(function(){var label=" + label
                + ";var buttons=Array.prototype.slice.call(document.querySelectorAll('button'));"
                + "var target=buttons.find(function(b){return (b.textContent||'').trim()===label;});"
                + "if(target){target.click();return 'ok';}return 'missing';})()";
        webView.evaluateJavascript(js, null);
    }

    private void showGalleryInfo() {
        String nativeLine = hmiAvailable
                ? "Native: HMI session (mobile spike)"
                : "Native: desktop only (mobile HMI host pending)";
        new AlertDialog.Builder(getContext())
                .setTitle("Gallery controls")
                .setMessage("Backend: CPU/Skia (mobile host)\nEngine: Android WebView\n" + nativeLine)
                .setPositiveButton("OK", null)
                .show();
    }

    private void place(View child, float x, float y, float width, float height) {
        int w = Math.max(0, Math.round(width));
        int h = Math.max(0, Math.round(height));
        child.measure(
                View.MeasureSpec.makeMeasureSpec(w, View.MeasureSpec.EXACTLY),
                View.MeasureSpec.makeMeasureSpec(h, View.MeasureSpec.EXACTLY));
        child.layout(Math.round(x), Math.round(y), Math.round(x) + w, Math.round(y) + h);
    }

    @Override
    protected void onLayout(boolean changed, int left, int top, int right, int bottom) {
        super.onLayout(changed, left, top, right, bottom);
        int width = getWidth();
        int height = getHeight();
        place(hmiInput, Math.max(0, width - 2), Math.max(0, height - 2), 2, 2);
        if (!galleryShellEnabled) {
            place(webView, 0, 0, width, height);
            place(nativeView, 0, 0, width, height);
            return;
        }
        float widthDp = width / density;
        float heightDp = height / density;
        layoutTablet = widthDp >= 600 && heightDp >= 500;
        layoutShort = heightDp < 500;
        float appBarHeight = layoutTablet ? dp(52) : (layoutShort ? dp(40) : dp(48));
        updateSectionStyles(layoutTablet, layoutShort);

        float buttonHeight = Math.min(dp(32), appBarHeight - dp(8));
        float centerY = (appBarHeight - buttonHeight) / 2;
        float moreSize = dp(30);
        float moreX = width - dp(12) - moreSize;
        float webWidth = dp(54);
        float nativeWidth = dp(62);
        float webX = moreX - dp(8) - webWidth;
        float nativeX = webX - dp(6) - nativeWidth;
        float brandWidth = Math.max(dp(60), nativeX - dp(20));
        place(brandView, dp(12), (appBarHeight - dp(20)) / 2, brandWidth, dp(20));
        place(nativeButton, nativeX, centerY, nativeWidth, buttonHeight);
        place(webButton, webX, centerY, webWidth, buttonHeight);
        place(moreButton, moreX, (appBarHeight - moreSize) / 2, moreSize, moreSize);

        float contentTop = appBarHeight;
        float contentHeight = height - contentTop;
        if (layoutTablet) {
            float sidebarWidth = dp(164);
            navBackground.setBackgroundColor(0xFF1F2937);
            place(navBackground, 0, contentTop, sidebarWidth, contentHeight);
            place(webView, sidebarWidth, contentTop, width - sidebarWidth, contentHeight);
            place(nativeView, sidebarWidth, contentTop, width - sidebarWidth, contentHeight);
            for (int i = 0; i < sectionButtons.length; i++) {
                place(sectionButtons[i], dp(12), contentTop + dp(12) + i * dp(48), sidebarWidth - dp(24), dp(40));
            }
        } else if (layoutShort) {
            float navHeight = dp(42);
            navBackground.setBackgroundColor(0xFFF5F7FA);
            place(navBackground, 0, contentTop, width, navHeight);
            place(webView, 0, contentTop + navHeight, width, contentHeight - navHeight);
            place(nativeView, 0, contentTop + navHeight, width, contentHeight - navHeight);
            float pad = dp(8);
            float gap = dp(4);
            float buttonWidth = (width - 2 * pad - 6 * gap) / 7f;
            for (int i = 0; i < sectionButtons.length; i++) {
                place(sectionButtons[i], pad + i * (buttonWidth + gap), contentTop + dp(5), buttonWidth, dp(32));
            }
        } else {
            float navHeight = dp(86);
            navBackground.setBackgroundColor(0xFFF5F7FA);
            place(navBackground, 0, contentTop, width, navHeight);
            place(webView, 0, contentTop + navHeight, width, contentHeight - navHeight);
            place(nativeView, 0, contentTop + navHeight, width, contentHeight - navHeight);
            float pad = dp(8);
            float gap = dp(6);
            float row0Width = (width - 2 * pad - 3 * gap) / 4f;
            float row1Width = (width - 2 * pad - 2 * gap) / 3f;
            for (int i = 0; i < sectionButtons.length; i++) {
                if (i < 4) {
                    place(sectionButtons[i], pad + i * (row0Width + gap), contentTop + dp(8), row0Width, dp(32));
                } else {
                    int col = i - 4;
                    place(sectionButtons[i], pad + col * (row1Width + gap), contentTop + dp(8) + dp(32) + dp(6), row1Width, dp(32));
                }
            }
        }
        if (nativeMode && hmiHandle != 0L) {
            int w = logicalNativeWidth();
            int h = logicalNativeHeight();
            if (w != hmiViewportWidth || h != hmiViewportHeight) {
                if (OmniLetJni.nativeHmiResize(hmiHandle, w, h) != 0) {
                    hmiViewportWidth = w;
                    hmiViewportHeight = h;
                    renderNativeFrame();
                } else {
                    Log.w(TAG, "hmi resize failed " + w + "x" + h);
                }
            }
        }
    }

    public void attach(Context context) {
        handle = OmniLetJni.nativeCreate(context.getFilesDir().getAbsolutePath());
        if (handle == 0L) {
            Log.e(TAG, "container create failed");
            return;
        }
        int cb = OmniLetJni.nativeSetEventCallback(handle, this);
        int av = OmniLetJni.nativeAttachView(handle, this);
        String pkg = extractPackage(context);
        File hmiScript = new File(hmiRoot, "pages/index/index.hmi.js");
        hmiAvailable = hmiScript.isFile();
        detectGalleryPackage(pkg);
        int op = OmniLetJni.nativeOpen(handle, pkg);
        Log.i(TAG, "attach=" + av + " callback=" + cb + " open=" + op + " pkg=" + pkg
                + " hmiAvailable=" + hmiAvailable);
    }

    public void foreground() {
        if (handle != 0L) {
            OmniLetJni.nativeForeground(handle);
        }
    }

    public void background() {
        if (handle != 0L) {
            OmniLetJni.nativeBackground(handle);
        }
    }

    public void destroyContainer() {
        long current = handle;
        handle = 0L;
        if (current != 0L) {
            OmniLetJni.nativeDetachView(current);
            OmniLetJni.nativeDestroy(current);
        }
        long hmi = hmiHandle;
        hmiHandle = 0L;
        if (hmi != 0L) {
            OmniLetJni.nativeHmiDestroy(hmi);
        }
        hmiInputFocused = false;
    }

    public void onContainerEvent(int kind, String message) {
        if (Looper.myLooper() != Looper.getMainLooper()) {
            mainHandler.post(() -> onContainerEvent(kind, message));
            return;
        }
        Log.i(TAG, "event kind=" + kind + " msg=" + message);
        if (kind == EVENT_READY) {
            try {
                JSONObject obj = new JSONObject(message);
                String root = obj.getString("packageRoot");
                String entry = obj.optString("entry", "index.html");
                packageRoot = root;
                pageReady = false;
                webView.loadUrl("https://" + VIRTUAL_HOST + "/" + entry);
            } catch (Exception err) {
                Log.e(TAG, "ready parse failed: " + err);
            }
        } else if (kind == EVENT_FRAME) {
            if (!pageReady) {
                pendingFrames.add(message);
            } else {
                dispatchFrame(message);
            }
        }
    }

    private void dispatchFrame(String message) {
        String literal = JSONObject.quote(message);
        webView.evaluateJavascript(
                "window.__omniletOnFrame && window.__omniletOnFrame(" + literal + ")", null);
    }

    private void flushPendingFrames() {
        if (!pageReady || pendingFrames.isEmpty()) {
            return;
        }
        List<String> frames = new ArrayList<>(pendingFrames);
        pendingFrames.clear();
        for (String frame : frames) {
            dispatchFrame(frame);
        }
    }

    private String extractPackage(Context context) {
        File dir = new File(context.getFilesDir(), "package");
        deleteChildren(dir);
        if (!dir.exists() && !dir.mkdirs()) {
            Log.e(TAG, "cannot create package dir");
            return dir.getAbsolutePath();
        }
        try {
            AssetManager assets = context.getAssets();
            String[] packaged = assets.list("package");
            if (packaged != null && packaged.length > 0) {
                copyAssetTree(assets, "package", dir);
            } else {
                copyAssetTree(assets, "", dir);
            }
        } catch (IOException err) {
            Log.e(TAG, "package extract failed: " + err);
        }
        File hmiDir = new File(context.getFilesDir(), "hmi");
        deleteChildren(hmiDir);
        hmiRoot = hmiDir.getAbsolutePath();
        try {
            AssetManager assets = context.getAssets();
            String[] hmiAssets = assets.list("hmi");
            if (hmiAssets != null && hmiAssets.length > 0) {
                if (!hmiDir.exists() && !hmiDir.mkdirs()) {
                    Log.e(TAG, "cannot create hmi dir");
                } else {
                    copyAssetTree(assets, "hmi", hmiDir);
                }
            }
        } catch (IOException err) {
            Log.e(TAG, "hmi extract failed: " + err);
        }
        return dir.getAbsolutePath();
    }

    private void deleteChildren(File dir) {
        File[] children = dir.listFiles();
        if (children == null) {
            return;
        }
        for (File child : children) {
            deleteRecursively(child);
        }
    }

    private void deleteRecursively(File target) {
        if (target.isDirectory()) {
            File[] children = target.listFiles();
            if (children != null) {
                for (File child : children) {
                    deleteRecursively(child);
                }
            }
        }
        target.delete();
    }

    private void copyAssetTree(AssetManager assets, String prefix, File targetDir) throws IOException {
        String[] names = assets.list(prefix);
        if (names == null) {
            return;
        }
        for (String name : names) {
            String child = prefix.isEmpty() ? name : prefix + "/" + name;
            String[] nested = assets.list(child);
            if (nested != null && nested.length > 0) {
                File subDir = new File(targetDir, name);
                if (!subDir.exists() && !subDir.mkdirs()) {
                    Log.w(TAG, "cannot create asset dir " + child);
                    continue;
                }
                copyAssetTree(assets, child, subDir);
                continue;
            }
            File dest = new File(targetDir, name);
            File parent = dest.getParentFile();
            if (parent != null && !parent.exists() && !parent.mkdirs()) {
                Log.w(TAG, "cannot create parent for " + child);
                continue;
            }
            try (InputStream in = assets.open(child);
                 OutputStream out = new FileOutputStream(dest)) {
                byte[] buffer = new byte[8192];
                int n;
                while ((n = in.read(buffer)) > 0) {
                    out.write(buffer, 0, n);
                }
            } catch (IOException skip) {
                Log.w(TAG, "skip asset " + child + ": " + skip);
            }
        }
    }

    private WebResourceResponse textResponse(int status, String reason, String body) {
        Map<String, String> headers = new HashMap<>();
        headers.put("Cache-Control", "no-store");
        return new WebResourceResponse("text/plain", "utf-8", status, reason, headers,
                new ByteArrayInputStream(body.getBytes(StandardCharsets.UTF_8)));
    }

    private String mimeFor(String path) {
        String lower = path.toLowerCase();
        if (lower.endsWith(".html") || lower.endsWith(".htm")) return "text/html";
        if (lower.endsWith(".js")) return "application/javascript";
        if (lower.endsWith(".css")) return "text/css";
        if (lower.endsWith(".json")) return "application/json";
        if (lower.endsWith(".png")) return "image/png";
        if (lower.endsWith(".svg")) return "image/svg+xml";
        if (lower.endsWith(".otf")) return "font/otf";
        return "application/octet-stream";
    }

    private static final java.util.Set<String> BUNDLED_FONT_PATHS = new java.util.HashSet<>(
            java.util.Arrays.asList(
                    "omnilet-fonts/NotoSansCJKsc-Regular.otf",
                    "omnilet-fonts/NotoSansCJKsc-Bold.otf"));

    private WebResourceResponse serveBundledFont(String assetPath) {
        try (InputStream in = getContext().getAssets().open(assetPath)) {
            byte[] data = readAllBytes(in);
            return new WebResourceResponse("font/otf", "utf-8", 200, "OK",
                    new HashMap<>(), new ByteArrayInputStream(data));
        } catch (IOException err) {
            Log.w(TAG, "bundled font missing err=" + err);
            return textResponse(404, "Not Found", "bundled font missing");
        }
    }

    private WebResourceResponse servePackage(String path) {
        String decoded = Uri.decode(path);
        String requestedRel = decoded.startsWith("/") ? decoded.substring(1) : decoded;
        if (BUNDLED_FONT_PATHS.contains(requestedRel)) {
            return serveBundledFont(requestedRel);
        }
        String root = packageRoot;
        if (root == null) {
            Log.w(TAG, "servePackage not opened path=" + path);
            return textResponse(404, "Not Found", "package not opened");
        }
        try {
            File rootDir = new File(root).getCanonicalFile();
            String rel = path.startsWith("/") ? path.substring(1) : path;
            if (rel.isEmpty()) {
                rel = "index.html";
            }
            File target = new File(rootDir, rel).getCanonicalFile();
            String prefix = rootDir.getPath() + File.separator;
            if (!target.getPath().startsWith(prefix)) {
                Log.w(TAG, "servePackage denied path=" + path);
                return textResponse(403, "Forbidden", "path denied");
            }
            if (!target.isFile()) {
                Log.w(TAG, "servePackage missing path=" + path + " target=" + target.getPath());
                return textResponse(404, "Not Found", "missing file");
            }
            try (InputStream in = new FileInputStream(target)) {
                byte[] data = readAllBytes(in);
                String mime = mimeFor(rel);
                if ("text/html".equals(mime)) {
                    data = injectMobileHtml(new String(data, StandardCharsets.UTF_8))
                            .getBytes(StandardCharsets.UTF_8);
                }
                return new WebResourceResponse(mime, "utf-8", 200, "OK",
                        new HashMap<>(), new ByteArrayInputStream(data));
            }
        } catch (IOException err) {
            Log.w(TAG, "servePackage io error path=" + path + " err=" + err);
            return textResponse(500, "Internal Error", "io error");
        }
    }

    private String injectMobileHtml(String html) {
        if (html.contains("name=\"viewport\"") || html.contains("name='viewport'")) {
            return html;
        }
        String css = galleryShellEnabled ? "" : readAsset("gallery-mobile.css");
        String head = "<meta name=\"viewport\" content=\"width=device-width, initial-scale=1, viewport-fit=cover\">\n"
                + (css.isEmpty() ? "" : "<style id=\"omnilet-mobile-style\">\n" + css + "\n</style>\n");
        int index = html.indexOf("</head>");
        if (index >= 0) {
            return html.substring(0, index) + head + html.substring(index);
        }
        return head + html;
    }

    private static byte[] readAllBytes(InputStream in) throws IOException {
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        byte[] buffer = new byte[8192];
        int n;
        while ((n = in.read(buffer)) > 0) {
            out.write(buffer, 0, n);
        }
        return out.toByteArray();
    }

    private String readAsset(String name) {
        try (InputStream in = getContext().getAssets().open(name)) {
            byte[] data = readAllBytes(in);
            return new String(data, StandardCharsets.UTF_8);
        } catch (IOException err) {
            return "";
        }
    }

    private final class Bridge {
        @JavascriptInterface
        public void postEvent(String json) {
            long current = handle;
            if (current != 0L) {
                int rc = OmniLetJni.nativePostEvent(current, json);
                Log.i(TAG, "postEvent rc=" + rc);
            }
        }

        @JavascriptInterface
        public void storageSet(String key, String value) {
            long current = handle;
            if (current == 0L || key == null) {
                return;
            }
            int rc = OmniLetJni.nativeStorageSet(current, key, value == null ? "" : value);
            Log.i(TAG, "storageSet key=" + key + " rc=" + rc);
        }

        @JavascriptInterface
        public String storageGet(String key) {
            long current = handle;
            if (current == 0L || key == null) {
                return null;
            }
            return OmniLetJni.nativeStorageGet(current, key);
        }
    }

    private final class ContainerWebViewClient extends WebViewClient {
        @Override
        public WebResourceResponse shouldInterceptRequest(WebView view, WebResourceRequest request) {
            Uri uri = request.getUrl();
            if (!"https".equals(uri.getScheme()) || !VIRTUAL_HOST.equals(uri.getHost())) {
                return textResponse(403, "Forbidden", "origin denied");
            }
            String path = uri.getPath();
            if (path == null || path.isEmpty() || "/".equals(path)) {
                path = "/index.html";
            }
            return servePackage(path);
        }

        @Override
        public void onPageFinished(WebView view, String url) {
            Log.i(TAG, "page finished " + url);
            String runtime = readAsset("omnilet-runtime.js");
            String bridge = readAsset("omnilet-bridge.js");
            String combined = runtime + "\n" + bridge;
            view.evaluateJavascript(combined, ignored -> {
                pageReady = true;
                flushPendingFrames();
                if (galleryShellEnabled) {
                    selectSection(selectedSection);
                }
            });
        }

        @Override
        public void onPageStarted(WebView view, String url, Bitmap favicon) {
            Log.i(TAG, "page started " + url);
            pageReady = false;
        }

        @Override
        public void onReceivedError(WebView view, WebResourceRequest request, WebResourceError error) {
            Log.w(TAG, "page error url=" + request.getUrl() + " code=" + error.getErrorCode()
                    + " desc=" + error.getDescription());
        }

        @Override
        public void onReceivedHttpError(WebView view, WebResourceRequest request, WebResourceResponse response) {
            Log.w(TAG, "http error url=" + request.getUrl() + " status=" + response.getStatusCode());
        }
    }
}
