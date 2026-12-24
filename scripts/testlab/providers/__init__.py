"""Testlab providers."""
IMPLEMENTED_PROVIDERS = ("linux-host", "android-emulator", "apple-local")


def get_provider(name):
    if name == "linux-host":
        from . import linux_host
        return linux_host
    if name == "android-emulator":
        from . import android_emulator
        return android_emulator
    if name == "apple-local":
        from . import apple_local
        return apple_local
    return None
