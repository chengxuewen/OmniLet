package dev.omnilet.demo;

final class OmniLetJni {
    static {
        System.loadLibrary("omnilet_android");
    }

    private OmniLetJni() {}

    static native int nativeAbiVersion();
    static native long nativeCreate(String dataDir);
    static native int nativeDestroy(long handle);
    static native int nativeAttachView(long handle, ContainerView view);
    static native int nativeDetachView(long handle);
    static native int nativeOpen(long handle, String packageDir);
    static native int nativeForeground(long handle);
    static native int nativeBackground(long handle);
    static native int nativeSetEventCallback(long handle, ContainerView view);
    static native int nativePostEvent(long handle, String eventJson);
    static native String nativeStorageGet(long handle, String key);
    static native int nativeStorageSet(long handle, String key, String value);
    static native long nativeHmiCreate(String hmiDir, int width, int height, float scale);
    static native int nativeHmiDestroy(long handle);
    static native int nativeHmiResize(long handle, int width, int height);
    static native int nativeHmiWidth(long handle);
    static native int nativeHmiHeight(long handle);
    static native byte[] nativeHmiRender(long handle);
    static native int nativeHmiTap(long handle, float x, float y);
    static native int nativeHmiTapSection(long handle, int index);
    static native int nativeHmiSelectedSection(long handle);
    static native int nativeHmiPointerTap(long handle, float x, float y);
    static native String nativeHmiInputValue(long handle);
    static native int nativeHmiInputCaret(long handle);
    static native int nativeHmiInsertText(long handle, String text);
    static native int nativeHmiBackspace(long handle);
    static native int nativeHmiConfirm(long handle);
    static native int nativeHmiBlur(long handle);
}
