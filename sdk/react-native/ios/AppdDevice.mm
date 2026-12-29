#import "AppdDevice.h"
#import <AuthenticationServices/AuthenticationServices.h>
#import <LocalAuthentication/LocalAuthentication.h>
#import <React/RCTUtils.h>
#import <Security/Security.h>

@interface AppdDevice () <ASWebAuthenticationPresentationContextProviding>
@end

@implementation AppdDevice {
  ASWebAuthenticationSession *_visit;
}

RCT_EXPORT_MODULE()

- (NSString *)random:(double)count {
  NSMutableData *bytes = [NSMutableData dataWithLength:(NSUInteger)count];
  // (It says no only where the system has none: then there is no app either.)
  if (SecRandomCopyBytes(kSecRandomDefault, bytes.length, bytes.mutableBytes) != errSecSuccess) abort();
  return [bytes base64EncodedStringWithOptions:0];
}

/// In the Keychain: no other app reads it, and no backup carries it to another device.
static NSMutableDictionary *item(NSString *name) {
  return [@{(id)kSecClass : (id)kSecClassGenericPassword, (id)kSecAttrService : @"dev.appd", (id)kSecAttrAccount : name} mutableCopy];
}

/// The Keychain keeps what is in it when an app is deleted, and whoever installs it again is not signed in as whoever had it before. The app's settings
/// went with it: where they do not say that this was done, all but the key of the node goes now. The origin knows the device by that. Where the Keychain
/// does not answer nobody is signed in, and it is tried again when the app is started the next time.
static BOOL cleared(void) {
  static BOOL done;
  static dispatch_once_t once;
  dispatch_once(&once, ^{
    NSUserDefaults *settings = NSUserDefaults.standardUserDefaults;
    if ((done = [settings boolForKey:@"appd-cleared"])) return;
    CFTypeRef found = nil;
    OSStatus asked = SecItemCopyMatching((CFDictionaryRef)@{(id)kSecClass : (id)kSecClassGenericPassword, (id)kSecAttrService : @"dev.appd", (id)kSecReturnAttributes : @YES, (id)kSecMatchLimit : (id)kSecMatchLimitAll}, &found);
    done = asked == errSecSuccess || asked == errSecItemNotFound;
    for (NSDictionary *one in (__bridge_transfer NSArray *)found) {
      NSString *name = one[(id)kSecAttrAccount];
      if (![name hasPrefix:@"node:"] && SecItemDelete((CFDictionaryRef)item(name)) != errSecSuccess) done = NO;
    }
    if (done) [settings setBool:YES forKey:@"appd-cleared"];
  });
  return done;
}

- (NSString *)kept:(NSString *)name {
  if (!cleared() && ![name hasPrefix:@"node:"]) return @"";
  NSMutableDictionary *asked = item(name);
  asked[(id)kSecReturnData] = @YES;
  CFTypeRef found = nil;
  if (SecItemCopyMatching((CFDictionaryRef)asked, &found) != errSecSuccess) return @"";
  return [[NSString alloc] initWithData:(__bridge_transfer NSData *)found encoding:NSUTF8StringEncoding] ?: @"";
}

- (NSNumber *)keep:(NSString *)name value:(NSString *)value {
  cleared();
  SecItemDelete((CFDictionaryRef)item(name));
  if (!value.length) return @YES;
  NSMutableDictionary *put = item(name);
  put[(id)kSecValueData] = [value dataUsingEncoding:NSUTF8StringEncoding];
  put[(id)kSecAttrAccessible] = (id)kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly;
  OSStatus status = SecItemAdd((CFDictionaryRef)put, nil);
  if (status != errSecSuccess) NSLog(@"appd: the Keychain does not keep %@: %d", name, (int)status);
  return @(status == errSecSuccess);
}

- (void)owner:(NSString *)reason resolve:(RCTPromiseResolveBlock)resolve reject:(RCTPromiseRejectBlock)reject {
  LAContext *context = [LAContext new];
  BOOL known = [context canEvaluatePolicy:LAPolicyDeviceOwnerAuthenticationWithBiometrics error:nil];
  // (iOS may end an app that asks for a face and does not say why.)
  if (context.biometryType == LABiometryTypeFaceID && ![[NSBundle mainBundle] objectForInfoDictionaryKey:@"NSFaceIDUsageDescription"]) {
    NSLog(@"appd: this app's Info.plist lacks NSFaceIDUsageDescription, so it cannot ask for the owner.");
    return resolve(@"none");
  }
#if TARGET_OS_SIMULATOR
  // A simulator has no owner, unless somebody enrolled a face for it.
  if (!known) return resolve(@"yes");
#endif
  if (!known && ![context canEvaluatePolicy:LAPolicyDeviceOwnerAuthentication error:nil]) return resolve(@"none");
  [context evaluatePolicy:LAPolicyDeviceOwnerAuthentication localizedReason:reason reply:^(BOOL yes, NSError *) { resolve(yes ? @"yes" : @"no"); }];
}

- (NSString *)id {
  return NSBundle.mainBundle.bundleIdentifier.lowercaseString ?: @"app";
}

/// The system's own window over the app, one at a time. People are signed in there as they are in their browser, and the app sees nothing of what they do.
- (void)visit:(NSString *)to back:(NSString *)back resolve:(RCTPromiseResolveBlock)resolve reject:(RCTPromiseRejectBlock)reject {
  dispatch_async(dispatch_get_main_queue(), ^{
    NSURL *url = [NSURL URLWithString:to], *there = [NSURL URLWithString:back];
    if (self->_visit || !url || !there.scheme) return resolve(@"");
    __block BOOL over = NO;
    void (^ends)(NSURL *, NSError *) = ^(NSURL *at, NSError *) {
      dispatch_async(dispatch_get_main_queue(), ^{
        if (over) return;
        over = YES;
        self->_visit = nil;
        resolve(at.absoluteString ?: @"");
      });
    };
    ASWebAuthenticationSession *visit = nil;
    if (@available(iOS 17.4, *)) {
      // (A page to come back to: the app's associated domains name that host.)
      if ([there.scheme isEqualToString:@"https"]) visit = [[ASWebAuthenticationSession alloc] initWithURL:url callback:[ASWebAuthenticationSessionCallback callbackWithHTTPSHost:there.host path:there.path] completionHandler:ends];
    }
    if (!visit) visit = [[ASWebAuthenticationSession alloc] initWithURL:url callbackURLScheme:there.scheme completionHandler:ends];
    visit.presentationContextProvider = self;
    self->_visit = visit;
    if (![visit start]) ends(nil, nil);
  });
}
- (ASPresentationAnchor)presentationAnchorForWebAuthenticationSession:(ASWebAuthenticationSession *)session {
  return RCTKeyWindow() ?: [UIWindow new];
}
// (iOS ends no app of which such a window is shown and brings somebody back to it afterwards.)
- (NSString *)came {
  return @"";
}

- (NSNumber *)development {
#if TARGET_OS_SIMULATOR
  return @YES;
#else
  return @NO;
#endif
}

// (Whoever opens an app that iOS had ended finds it as if they had closed it themselves.)
- (void)was:(RCTPromiseResolveBlock)resolve reject:(RCTPromiseRejectBlock)reject { resolve(@""); }
- (void)remember:(NSString *)where {}

- (std::shared_ptr<facebook::react::TurboModule>)getTurboModule:(const facebook::react::ObjCTurboModule::InitParams &)params {
  return std::make_shared<facebook::react::NativeAppdDeviceSpecJSI>(params);
}

@end
