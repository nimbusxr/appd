#import "AppdMap.h"

#import <react/renderer/components/AppdMapSpec/ComponentDescriptors.h>
#import <react/renderer/components/AppdMapSpec/EventEmitters.h>
#import <react/renderer/components/AppdMapSpec/Props.h>
#import <react/renderer/components/AppdMapSpec/RCTComponentViewHelpers.h>

using namespace facebook::react;

/// What is used here of `view/MapView.swift`. (Xcode makes a header of that, and does not let Objective-C++ find it.)
@interface AppdMapView : UIView
@property (nonatomic, copy) void (^moved)(NSArray<NSNumber *> *places);
- (void)takesWithCenter:(NSArray<NSNumber *> *)center zoom:(double)zoom places:(NSArray<NSNumber *> *)places;
@end

@interface AppdMap () <RCTAppdMapViewProtocol>
@end

@implementation AppdMap {
    AppdMapView *_map;
    NSArray<NSNumber *> *_places;
    NSMutableArray<UIView *> *_over;
}

+ (ComponentDescriptorProvider)componentDescriptorProvider { return concreteComponentDescriptorProvider<AppdMapComponentDescriptor>(); }
/// (A view that was used before is not used again: it would come in from where somebody had moved the last one.)
+ (BOOL)shouldBeRecycled { return NO; }

- (instancetype)initWithFrame:(CGRect)frame {
    if (self = [super initWithFrame:frame]) {
        static const auto nothing = std::make_shared<const AppdMapProps>();
        _props = nothing;
        _map = [AppdMapView new];
        _over = [NSMutableArray new];
        __weak AppdMap *weak = self;
        _map.moved = ^(NSArray<NSNumber *> *places) { [weak moved:places]; };
        self.contentView = _map;
    }
    return self;
}

static NSArray<NSNumber *> *array(const std::vector<double> &all) {
    NSMutableArray<NSNumber *> *to = [NSMutableArray new];
    for (double one : all) [to addObject:@(one)];
    return to;
}
- (void)updateProps:(const Props::Shared &)props oldProps:(const Props::Shared &)before {
    [super updateProps:props oldProps:before];
    const auto &says = static_cast<const AppdMapProps &>(*props);
    [_map takesWithCenter:array(says.center) zoom:says.zoom places:array(says.places)];
}

- (void)mountChildComponentView:(UIView<RCTComponentViewProtocol> *)child index:(NSInteger)index {
    [_over insertObject:child atIndex:index];
    if (index + 1 < (NSInteger)_over.count) [_map insertSubview:child belowSubview:_over[index + 1]]; else [_map addSubview:child];
    [self puts];
}
- (void)unmountChildComponentView:(UIView<RCTComponentViewProtocol> *)child index:(NSInteger)index { [_over removeObjectAtIndex:index]; [child removeFromSuperview]; }

- (void)moved:(NSArray<NSNumber *> *)places { _places = places; [self puts]; }
/// Each where it stands now. One that has no place yet is not seen.
- (void)puts {
    [_over enumerateObjectsUsingBlock:^(UIView *view, NSUInteger i, BOOL *) {
        view.hidden = i * 2 + 1 >= self->_places.count;
        if (!view.hidden) view.transform = CGAffineTransformMakeTranslation(self->_places[i * 2].doubleValue, self->_places[i * 2 + 1].doubleValue);
    }];
}
@end
