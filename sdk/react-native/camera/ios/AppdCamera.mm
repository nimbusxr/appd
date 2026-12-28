#import "AppdCamera.h"

#import <react/renderer/components/AppdCameraSpec/ComponentDescriptors.h>
#import <react/renderer/components/AppdCameraSpec/EventEmitters.h>
#import <react/renderer/components/AppdCameraSpec/Props.h>
#import <react/renderer/components/AppdCameraSpec/RCTComponentViewHelpers.h>

using namespace facebook::react;

/// What is used here of `view/CameraView.swift`. (Xcode makes a header of that, and does not let Objective-C++ find it.)
@interface AppdCameraView : UIView
@property (nonatomic, copy, nullable) NSArray<NSString *> *formats;
@property (nonatomic, copy) void (^found)(NSString *code);
+ (void)ask:(void (^)(BOOL may))answer;
- (void)begins:(void (^)(void))cannot;
- (void)ends;
@end

@interface AppdCamera () <RCTAppdCameraViewProtocol>
@end

@implementation AppdCamera {
    AppdCameraView *_camera;
}

+ (ComponentDescriptorProvider)componentDescriptorProvider { return concreteComponentDescriptorProvider<AppdCameraComponentDescriptor>(); }
/// (A view that was used before is not used again: what it had read would be known in the next place.)
+ (BOOL)shouldBeRecycled { return NO; }

- (instancetype)initWithFrame:(CGRect)frame {
    if (self = [super initWithFrame:frame]) {
        static const auto nothing = std::make_shared<const AppdCameraProps>();
        _props = nothing;
        _camera = [AppdCameraView new];
        __weak AppdCamera *weak = self;
        _camera.found = ^(NSString *code) { if (auto to = [weak to]) to->onFound({.code = std::string(code.UTF8String)}); };
        self.contentView = _camera;
    }
    return self;
}

- (void)updateProps:(const Props::Shared &)props oldProps:(const Props::Shared &)before {
    NSMutableArray<NSString *> *formats = [NSMutableArray new];
    for (const auto &one : static_cast<const AppdCameraProps &>(*props).formats) [formats addObject:@(one.c_str())];
    _camera.formats = formats;
    [super updateProps:props oldProps:before];
}

/// A sheet that is closed and a screen under another are in no window.
- (void)didMoveToWindow {
    [super didMoveToWindow];
    if (!self.window) return [_camera ends];
    __weak AppdCamera *weak = self;
    [AppdCameraView ask:^(BOOL may) { [weak mayBegin:may]; }];
}
- (void)mayBegin:(BOOL)may {
    if (!self.window) return;
    if (!may) return [self cannot];
    __weak AppdCamera *weak = self;
    [_camera begins:^{ [weak cannot]; }];
}
- (void)cannot { if (auto to = [self to]) to->onCannot({}); }
- (std::shared_ptr<const AppdCameraEventEmitter>)to { return std::static_pointer_cast<const AppdCameraEventEmitter>(_eventEmitter); }
@end
