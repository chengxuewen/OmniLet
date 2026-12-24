#import "OmniLetBridge.h"
#import "omnilet_ios.h"

@interface OmniLetBridge () {
    void *_handle;
}
@property (nonatomic, copy, nullable) OmniLetEventHandler handler;
@end

static void omnilet_event_callback(void *user_data, uint32_t kind, const char *message) {
    if (user_data == NULL) {
        return;
    }
    OmniLetBridge *bridge = (__bridge OmniLetBridge *)user_data;
    NSString *text = message ? [NSString stringWithUTF8String:message] : @"";
    OmniLetEventHandler handler = bridge.handler;
    if (handler != nil) {
        dispatch_async(dispatch_get_main_queue(), ^{
            handler(kind, text);
        });
    }
}

@implementation OmniLetBridge

+ (uint32_t)abiVersion {
    return omnilet_ios_abi_version();
}

- (nullable instancetype)initWithDataDir:(NSString *)dataDir error:(NSError **)error {
    self = [super init];
    if (self == nil) {
        return nil;
    }
    _handle = omnilet_ios_create(dataDir.UTF8String, omnilet_event_callback, (__bridge void *)self);
    if (_handle == NULL) {
        if (error != NULL) {
            *error = [NSError errorWithDomain:@"OmniLetBridge"
                                         code:1
                                     userInfo:@{NSLocalizedDescriptionKey: @"omnilet_ios_create failed"}];
        }
        return nil;
    }
    return self;
}

- (int32_t)setEventHandler:(OmniLetEventHandler)handler {
    self.handler = handler;
    return 0;
}

- (int32_t)attachView:(nullable void *)nativeView {
    return omnilet_ios_attach_view(_handle, nativeView);
}

- (int32_t)openPackage:(NSString *)packageDir {
    return omnilet_ios_open(_handle, packageDir.UTF8String);
}

- (int32_t)foreground {
    return omnilet_ios_foreground(_handle);
}

- (int32_t)background {
    return omnilet_ios_background(_handle);
}

- (int32_t)postEventJSON:(NSString *)json {
    return omnilet_ios_post_event(_handle, json.UTF8String);
}

- (int32_t)storageSet:(NSString *)key value:(NSString *)value {
    return omnilet_ios_storage_set(_handle, key.UTF8String, value.UTF8String);
}

- (nullable NSString *)storageGet:(NSString *)key {
    char *value = omnilet_ios_storage_get(_handle, key.UTF8String);
    if (value == NULL) {
        return nil;
    }
    NSString *text = [NSString stringWithUTF8String:value];
    omnilet_ios_free_string(value);
    return text;
}

- (int32_t)destroy {
    if (_handle == NULL) {
        return 0;
    }
    int32_t code = omnilet_ios_destroy(_handle);
    _handle = NULL;
    return code;
}

- (void)dealloc {
    [self destroy];
}

@end
