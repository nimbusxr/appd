/**
 * What a component tells the piece `scene`, a view in three dimensions. Metres; y is up, x
 * to the right, and z towards whoever looks. All of it is in sight at first, whatever its
 * size
 */
export interface Scene {
    /**
     * The colour of whatever has the key that stands under `name`
     */
    chosen?: string;
    /**
     * Where the key of what was pressed stands on the screen
     */
    name?:  string;
    things: Thing[];
    view?:  View;
}

/**
 * One thing in it. It has one of `box`, `sphere`, `cylinder`, `shape`, `line` and `block`.
 * What an app does not know is left out, or its `fallback` is there
 */
export interface Thing {
    /**
     * Where its middle is. Left out: at 0, 0, 0
     */
    at?: [number, number, number, ...number[]];
    /**
     * Any block. It stands upright with the middle of its lower edge at the place, equally
     * large from wherever one looks
     */
    block?: unknown;
    box?:   Cuboid;
    /**
     * As in the style of a block. Left out: `line`
     */
    color?: string;
    /**
     * It stands
     */
    cylinder?: Cylinder;
    fallback?: Thing;
    /**
     * Which one it is. What has a key can be pressed
     */
    key?: string;
    /**
     * What it is called, for whoever hears the screen or goes by keys
     */
    label?: string;
    /**
     * A way through points, so thick; with `dash` in pieces that long, and half as much between
     * them
     */
    line?:    Line;
    opacity?: number;
    /**
     * In degrees: around the upright axis; or around x, y and z, of which z is done first, then
     * x, and the upright axis last
     */
    rotate?: [number, number, number, ...number[]] | number;
    /**
     * An outline on the floor, pulled up. Its points are counted from `at`, which is in the
     * middle of its height. It has no holes and does not cross itself
     */
    shape?:  Shape;
    sphere?: Sphere;
    /**
     * Said again, what has the same key and is of the same kind goes there in so many
     * milliseconds: its place, its size, how it is turned and its colour alike. What is new
     * beside others comes in, in that time. Give what only changes its colour, as when it is
     * chosen, a short one (150), or it answers late to a touch
     */
    transition?: number;
}

export interface Cuboid {
    size: [number, number, number, ...number[]];
}

/**
 * It stands
 */
export interface Cylinder {
    height: number;
    radius: number;
}

/**
 * A way through points, so thick; with `dash` in pieces that long, and half as much between
 * them
 */
export interface Line {
    dash?:  number;
    points: [[number, number, number, ...number[]], [number, number, number, ...number[]], ...[number, number, number, ...number[]][]];
    width?: number;
}

/**
 * An outline on the floor, pulled up. Its points are counted from `at`, which is in the
 * middle of its height. It has no holes and does not cross itself
 */
export interface Shape {
    height: number;
    points: [[number, number, ...number[]], [number, number, ...number[]], [number, number, ...number[]], ...[number, number, ...number[]][]];
}

export interface Sphere {
    radius: number;
}

/**
 * From where one looks at first, in degrees
 */
export interface View {
    /**
     * What the buttons for looking around are called. One that has no name is not there
     */
    labels?: Labels;
    /**
     * 0 from the side, 90 straight down
     */
    tilt?: number;
    /**
     * Around the upright axis, to the right
     */
    turn?: number;
}

/**
 * What the buttons for looking around are called. One that has no name is not there
 */
export interface Labels {
    closer?:  string;
    down?:    string;
    further?: string;
    left?:    string;
    right?:   string;
    up?:      string;
}
