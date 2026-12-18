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
}
