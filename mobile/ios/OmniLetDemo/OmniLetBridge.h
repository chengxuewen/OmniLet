#import <Foundation/Foundation.h>

NS_ASSUME_NONNULL_BEGIN

typedef void (^OmniLetEventHandler)(uint32_t kind, NSString *message);

@interface OmniLetBridge : NSObject

+ (uint32_t)abiVersion;
- (nullable instancetype)initWithDataDir:(NSString *)dataDir error:(NSError **)error;
- (int32_t)setEventHandler:(OmniLetEventHandler)handler;
- (int32_t)attachView:(nullable void *)nativeView;
- (int32_t)openPackage:(NSString *)packageDir;
- (int32_t)foreground;
- (int32_t)background;
- (int32_t)postEventJSON:(NSString *)json;
- (int32_t)storageSet:(NSString *)key value:(NSString *)value;
- (nullable NSString *)storageGet:(NSString *)key;
- (int32_t)destroy;
- (nullable void *)hmiCreate:(NSString *)hmiDir width:(uint32_t)width height:(uint32_t)height scale:(float)scale;
- (int32_t)hmiDestroy:(void *)handle;
- (int32_t)hmiResize:(void *)handle width:(uint32_t)width height:(uint32_t)height;
- (uint32_t)hmiWidth:(void *)handle;
- (uint32_t)hmiHeight:(void *)handle;
- (nullable NSData *)hmiRender:(void *)handle;
- (int32_t)hmiTap:(void *)handle x:(float)x y:(float)y;
- (int32_t)hmiTapSection:(void *)handle index:(int32_t)index;
- (int32_t)hmiSelectedSection:(void *)handle;
- (int32_t)hmiPointerTap:(void *)handle x:(float)x y:(float)y;
- (nullable NSString *)hmiInputValue:(void *)handle;
- (int32_t)hmiInputCaret:(void *)handle;
- (int32_t)hmiInsertText:(void *)handle text:(NSString *)text;
- (int32_t)hmiBackspace:(void *)handle;
- (int32_t)hmiConfirm:(void *)handle;
- (int32_t)hmiBlur:(void *)handle;

@end

NS_ASSUME_NONNULL_END
