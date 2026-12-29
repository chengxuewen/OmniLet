package dev.omnilet.demo;

import android.content.Context;
import android.content.pm.ApplicationInfo;
import android.content.res.AssetManager;
import android.graphics.Bitmap;
import android.net.Uri;
import android.os.Handler;
import android.os.Looper;
import android.util.Log;
import android.view.View;
import android.webkit.ConsoleMessage;
import android.webkit.JavascriptInterface;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceError;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.FrameLayout;

import org.json.JSONObject;

import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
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
    private final Handler mainHandler = new Handler(Looper.getMainLooper());
    private final List<String> pendingFrames = new ArrayList<>();
    private volatile long handle = 0L;
    private volatile String packageRoot = null;
    private boolean pageReady = false;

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
        int op = OmniLetJni.nativeOpen(handle, pkg);
        Log.i(TAG, "attach=" + av + " callback=" + cb + " open=" + op + " pkg=" + pkg);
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
        return "application/octet-stream";
    }

    private WebResourceResponse servePackage(String path) {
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
        String css = readAsset("gallery-mobile.css");
        String head = "<meta name=\"viewport\" content=\"width=device-width, initial-scale=1, viewport-fit=cover\">\n"
                + "<style id=\"omnilet-mobile-style\">\n" + css + "\n</style>\n";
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
