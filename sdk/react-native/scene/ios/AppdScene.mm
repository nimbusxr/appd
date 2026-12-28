#import "AppdScene.h"

#import <react/renderer/components/AppdSceneSpec/ComponentDescriptors.h>
#import <react/renderer/components/AppdSceneSpec/EventEmitters.h>
#import <react/renderer/components/AppdSceneSpec/Props.h>
#import <react/renderer/components/AppdSceneSpec/RCTComponentViewHelpers.h>
#import <react/utils/FollyConvert.h>

using namespace facebook::react;

/// What is used here of `view/SceneView.swift`. (Xcode makes a header of that, and does not let Objective-C++ find it.)
@interface AppdSceneView : UIView
@property (nonatomic, copy) void (^pressed)(NSString *key);
@property (nonatomic, copy) void (^moved)(NSArray<NSNumber *> *places);
@property (nonatomic, copy) void (^cannot)(void);
- (void)takes:(NSDictionary *)scene chosen:(nullable NSString *)chosen still:(BOOL)still color:(UIColor * (^)(NSString *word))color;
- (void)goesWithTurn:(double)turn tilt:(double)tilt near:(double)near now:(BOOL)now;
@end

@interface AppdScene () <RCTAppdSceneViewProtocol>
@end

@implementation AppdScene {
    AppdSceneView *_scene;
    NSArray<NSNumber *> *_places;
    /// The finger that is down began on the scene, and not on something that stands in it.
    BOOL _onScene;
}

+ (ComponentDescriptorProvider)componentDescriptorProvider { return concreteComponentDescriptorProvider<AppdSceneComponentDescriptor>(); }
/// (A view that was used before is not used again: it would come in from how somebody had turned the last one.)
+ (BOOL)shouldBeRecycled { return NO; }

- (instancetype)initWithFrame:(CGRect)frame {
    if (self = [super initWithFrame:frame]) {
        static const auto nothing = std::make_shared<const AppdSceneProps>();
        _props = nothing;
        _scene = [AppdSceneView new];
        __weak AppdScene *weak = self;
        _scene.pressed = ^(NSString *key) { [weak pressed:key]; };
        _scene.moved = ^(NSArray<NSNumber *> *places) { [weak moved:places]; };
        _scene.cannot = ^{ if (auto to = [weak to]) to->onCannot({}); };
        self.contentView = _scene;
    }
    return self;
}

static NSDictionary *dictionary(const folly::dynamic &said) {
    id all = said.isObject() ? convertFollyDynamicToId(said) : nil;
    return [all isKindOfClass:NSDictionary.class] ? all : @{};
}
- (void)updateProps:(const Props::Shared &)props oldProps:(const Props::Shared &)before {
    [super updateProps:props oldProps:before];
    const auto &says = static_cast<const AppdSceneProps &>(*props);
    NSDictionary *colors = dictionary(says.colors);
    [_scene takes:dictionary(says.scene) chosen:says.chosen.empty() ? nil : @(says.chosen.c_str()) still:UIAccessibilityIsReduceMotionEnabled() color:^(NSString *word) {
        const uint32_t it = [colors[word] unsignedIntValue];
        return [UIColor colorWithRed:((it >> 16) & 255) / 255.0 green:((it >> 8) & 255) / 255.0 blue:(it & 255) / 255.0 alpha:(it >> 24) / 255.0];
    }];
    [self puts];
}

/// What stands in it is in the scene's own view: so a finger that begins on it turns the scene as well.
- (void)mountChildComponentView:(UIView<RCTComponentViewProtocol> *)child index:(NSInteger)index { [_scene insertSubview:child atIndex:index]; [self puts]; }
- (void)unmountChildComponentView:(UIView<RCTComponentViewProtocol> *)child index:(NSInteger)index { [child removeFromSuperview]; }

- (void)moved:(NSArray<NSNumber *> *)places { _places = places; [self puts]; }
/// Each where it stands now, over those that are further away. One that has no place is not seen.
- (void)puts {
    const auto &stands = static_cast<const AppdSceneProps &>(*_props).stands;
    [_scene.subviews enumerateObjectsUsingBlock:^(UIView *view, NSUInteger i, BOOL *) {
        double seen = 0;
        for (NSUInteger n = 0; i < stands.size() && n + 4 < self->_places.count; n += 5) {
            if (self->_places[n].intValue != stands[i]) continue;
            view.transform = CGAffineTransformMakeTranslation(self->_places[n + 1].doubleValue, self->_places[n + 2].doubleValue);
            view.layer.zPosition = 1 / (1 + self->_places[n + 3].doubleValue); seen = self->_places[n + 4].doubleValue;
        }
        // (React Native says anew how much is seen of a view whenever it changes one, and not whether it is hidden.)
        view.alpha = seen; view.hidden = seen <= 0;
    }];
}

- (UIView *)hitTest:(CGPoint)point withEvent:(UIEvent *)event { UIView *hit = [super hitTest:point withEvent:event]; _onScene = hit == _scene; return hit; }
- (void)pressed:(NSString *)key { if (auto to = _onScene ? [self to] : nullptr) to->onPressed({.key = std::string(key.UTF8String)}); }
- (void)handleCommand:(const NSString *)name args:(const NSArray *)args { RCTAppdSceneHandleCommand(self, name, args); }
- (void)goes:(double)turn tilt:(double)tilt near:(double)near { [_scene goesWithTurn:turn tilt:tilt near:near now:NO]; }
- (std::shared_ptr<const AppdSceneEventEmitter>)to { return std::static_pointer_cast<const AppdSceneEventEmitter>(_eventEmitter); }
@end
