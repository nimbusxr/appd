import Appd
import AppdUI
import SceneKit
import SwiftUI

/// A place in three dimensions: the floor, what stands on it, where you are, and the way.
struct StoreFloor: View {
    let plan: JSON
    @Environment(\.wide) private var wide

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            StoreMap(plan: plan)
                .aspectRatio(wide ? 2.0 : 1.5, contentMode: .fit)
                .frame(maxHeight: 520)
                .accessibilityElement()
                .accessibilityLabel("Map of \(plan["title"].text)")
                .accessibilityAddTraits(.isImage)
            VStack(alignment: .leading, spacing: 8) {
                HStack(alignment: .firstTextBaseline, spacing: 8) {
                    Text(plan["title"].text).font(.subheadline.weight(.semibold))
                    Text(plan["note"].text).font(.footnote).foregroundStyle(Look.soft)
                }
                if !plan["toward"].isNull {
                    HStack(spacing: 10) {
                        Image(systemName: "mappin.and.ellipse").foregroundStyle(Look.signal)
                        VStack(alignment: .leading, spacing: 1) {
                            Text(plan["toward"]["label"].text).font(.subheadline.weight(.semibold))
                            if !plan["toward"]["note"].text.isEmpty { Text(plan["toward"]["note"].text).font(.footnote).foregroundStyle(Look.soft) }
                        }
                    }
                    .padding(.horizontal, 13).padding(.vertical, 10)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .background(.white, in: RoundedRectangle(cornerRadius: 12))
                }
            }
            .padding(14)
        }
        .background(Look.wash)
        .clipShape(RoundedRectangle(cornerRadius: 18))
    }
}

/// The scene itself. What stands still is built once; where you are moves, and the way is
/// drawn again when it changes.
struct StoreMap: UIViewRepresentable {
    let plan: JSON

    func makeCoordinator() -> Stage { Stage() }

    func makeUIView(context: Context) -> SCNView {
        let view = SCNView()
        view.scene = context.coordinator.scene
        view.backgroundColor = UIColor(Look.wash)
        view.antialiasingMode = .multisampling4X
        view.allowsCameraControl = true
        view.defaultCameraController.interactionMode = .orbitTurntable
        view.defaultCameraController.maximumVerticalAngle = 85
        view.defaultCameraController.minimumVerticalAngle = 15
        view.autoenablesDefaultLighting = false
        context.coordinator.show(plan)
        return view
    }

    func updateUIView(_ view: SCNView, context: Context) {
        context.coordinator.show(plan)
    }

    final class Stage {
        let scene = SCNScene()
        private let still = SCNNode(), way = SCNNode(), you = SCNNode(), eye = SCNNode()
        private var built: JSON = .null, drawn: JSON = .null
        private var w = 30.0, d = 20.0

        init() {
            scene.rootNode.addChildNode(still)
            scene.rootNode.addChildNode(way)
            scene.rootNode.addChildNode(eye)

            let ambient = SCNLight()
            ambient.type = .ambient
            ambient.intensity = 620
            let fill = SCNNode()
            fill.light = ambient
            scene.rootNode.addChildNode(fill)
            let sun = SCNLight()
            sun.type = .directional
            sun.intensity = 720
            sun.castsShadow = true
            sun.shadowMode = .deferred
            sun.shadowRadius = 9
            sun.shadowSampleCount = 16
            sun.shadowColor = UIColor.black.withAlphaComponent(0.22)
            sun.orthographicScale = 30
            let above = SCNNode()
            above.light = sun
            above.eulerAngles = SCNVector3(-1.05, 0.5, 0)
            scene.rootNode.addChildNode(above)

            // You: a dot with a ring that breathes, so the eye finds it.
            let dot = SCNSphere(radius: 0.5)
            dot.firstMaterial?.diffuse.contents = UIColor(Look.way)
            dot.firstMaterial?.emission.contents = UIColor(Look.way).withAlphaComponent(0.35)
            let body = SCNNode(geometry: dot)
            body.position.y = 0.55
            let halo = SCNCylinder(radius: 1.0, height: 0.02)
            halo.firstMaterial?.diffuse.contents = UIColor(Look.way).withAlphaComponent(0.25)
            halo.firstMaterial?.lightingModel = .constant
            let ring = SCNNode(geometry: halo)
            ring.position.y = 0.07
            ring.runAction(.repeatForever(.sequence([
                .group([.scale(to: 2.1, duration: 1.3), .fadeOpacity(to: 0.1, duration: 1.3)]),
                .group([.scale(to: 1, duration: 0), .fadeOpacity(to: 1, duration: 0)]),
            ])))
            you.addChildNode(body)
            you.addChildNode(ring)
            you.isHidden = true
            scene.rootNode.addChildNode(you)
        }

        func show(_ plan: JSON) {
            let standing: JSON = .object(["floor": plan["floor"], "fixtures": plan["fixtures"], "door": plan["door"]])
            if standing != built {
                built = standing
                build(plan)
            }
            let marked: JSON = .object(["path": plan["path"], "pin": plan["pin"]])
            if marked != drawn {
                drawn = marked
                mark(plan)
            }
            if let x = plan["you"]["x"].number, let z = plan["you"]["z"].number {
                let at = spot(x, z, 0)
                if you.isHidden {
                    you.position = at
                    you.isHidden = false
                } else {
                    SCNTransaction.begin()
                    SCNTransaction.animationDuration = 0.9
                    SCNTransaction.animationTimingFunction = CAMediaTimingFunction(name: .easeInEaseOut)
                    you.position = at
                    SCNTransaction.commit()
                }
            } else {
                you.isHidden = true
            }
        }

        /// A place on the plan, in the scene: the plan's middle is the scene's.
        private func spot(_ x: Double, _ z: Double, _ y: Double) -> SCNVector3 {
            SCNVector3(Float(x - w / 2), Float(y), Float(z - d / 2))
        }

        private func build(_ plan: JSON) {
            still.childNodes.forEach { $0.removeFromParentNode() }
            w = plan["floor"]["w"].number ?? 30
            d = plan["floor"]["d"].number ?? 20

            let slab = SCNBox(width: w + 1.2, height: 0.3, length: d + 1.2, chamferRadius: 0.25)
            slab.firstMaterial?.diffuse.contents = UIColor.white
            let floor = SCNNode(geometry: slab)
            floor.position.y = -0.15
            still.addChildNode(floor)

            for fixture in plan["fixtures"].list {
                let fw = fixture["w"].number ?? 4, fd = fixture["d"].number ?? 2, fh = fixture["h"].number ?? 1.6
                let goal = fixture["goal"].isTrue
                let (r, g, b) = rgb(fixture["color"].text.isEmpty ? "#d8dee6" : fixture["color"].text)
                let color = goal ? UIColor(Look.way) : UIColor(red: r, green: g, blue: b, alpha: 1)
                let box = SCNBox(width: fw, height: fh, length: fd, chamferRadius: 0.08)
                let side = SCNMaterial()
                side.diffuse.contents = color
                let lid = SCNMaterial()
                lid.diffuse.contents = label(fixture["label"].text, on: color, light: goal, width: fw, depth: fd)
                box.materials = [side, side, side, side, lid, side]
                let node = SCNNode(geometry: box)
                node.position = spot((fixture["x"].number ?? 0) + fw / 2, (fixture["z"].number ?? 0) + fd / 2, fh / 2)
                node.castsShadow = true
                still.addChildNode(node)
            }

            if let x = plan["door"]["x"].number, let z = plan["door"]["z"].number {
                let mat = SCNPlane(width: 5, height: 1.1)
                mat.firstMaterial?.diffuse.contents = label("ENTRANCE", on: UIColor(Color(hex: "#fbfaf8")), light: false, width: 5, depth: 1.1, quiet: true)
                mat.firstMaterial?.lightingModel = .constant
                let node = SCNNode(geometry: mat)
                node.eulerAngles.x = -.pi / 2
                node.position = spot(x, min(z, d) - 0.9, 0.02)
                still.addChildNode(node)
            }

            // Seen from the entrance, from above and behind it: all of the floor, at an angle.
            // The floor's whole width is in view whatever the shape of the room it is shown in.
            let camera = SCNCamera()
            camera.projectionDirection = .horizontal
            camera.fieldOfView = 42
            camera.zNear = 1
            camera.zFar = 400
            eye.camera = camera
            let far = (w / 2 + 2.5) / tan(21 * Double.pi / 180) * 1.1, tilt = 54 * Double.pi / 180
            eye.position = SCNVector3(0, Float(sin(tilt) * far), Float(cos(tilt) * far + d * 0.05))
            eye.look(at: SCNVector3(0, 0, Float(d * 0.05)))
        }

        private func mark(_ plan: JSON) {
            way.childNodes.forEach { $0.removeFromParentNode() }
            let points = plan["path"].list.compactMap { point -> (Double, Double)? in
                guard let x = point.list.first?.number, let z = point.list.last?.number else { return nil }
                return (x, z)
            }
            // The way: dashes on the floor, from you to what you are looking for.
            for (from, to) in zip(points, points.dropFirst()) {
                let dx = to.0 - from.0, dz = to.1 - from.1, length = (dx * dx + dz * dz).squareRoot()
                guard length > 0.05 else { continue }
                var along = 0.3
                while along < length {
                    let dash = SCNBox(width: 0.3, height: 0.05, length: 0.62, chamferRadius: 0.025)
                    dash.firstMaterial?.diffuse.contents = UIColor(Look.way)
                    dash.firstMaterial?.lightingModel = .constant
                    let node = SCNNode(geometry: dash)
                    node.position = spot(from.0 + dx * along / length, from.1 + dz * along / length, 0.05)
                    node.eulerAngles.y = Float(atan2(dx, dz))
                    way.addChildNode(node)
                    along += 1.1
                }
            }
            if let x = plan["pin"]["x"].number, let z = plan["pin"]["z"].number {
                let pin = SCNNode()
                let head = SCNSphere(radius: 0.62)
                head.firstMaterial?.diffuse.contents = UIColor(Look.signal)
                let top = SCNNode(geometry: head)
                top.position.y = 1.65
                let cone = SCNCone(topRadius: 0.5, bottomRadius: 0.02, height: 1.3)
                cone.firstMaterial?.diffuse.contents = UIColor(Look.signal)
                let stem = SCNNode(geometry: cone)
                stem.position.y = 0.7
                pin.addChildNode(top)
                pin.addChildNode(stem)
                pin.position = spot(x, z, 1.9)
                pin.runAction(.repeatForever(.sequence([.moveBy(x: 0, y: 0.5, z: 0, duration: 0.7), .moveBy(x: 0, y: -0.5, z: 0, duration: 0.7)])))
                pin.childNodes.forEach { $0.castsShadow = false }
                way.addChildNode(pin)
            }
        }

        /// A fixture's top with its name on it, as a picture the box wears.
        private func label(_ text: String, on color: UIColor, light: Bool, width: Double, depth: Double, quiet: Bool = false) -> UIImage {
            let scale = 56.0
            let size = CGSize(width: width * scale, height: depth * scale)
            return UIGraphicsImageRenderer(size: size).image { context in
                var white: CGFloat = 0, alpha: CGFloat = 0
                var r: CGFloat = 0, g: CGFloat = 0, b: CGFloat = 0
                color.getRed(&r, green: &g, blue: &b, alpha: &alpha)
                white = quiet ? 0 : 0.28
                UIColor(red: r + (1 - r) * white, green: g + (1 - g) * white, blue: b + (1 - b) * white, alpha: 1).setFill()
                context.fill(CGRect(origin: .zero, size: size))
                let font = UIFont.systemFont(ofSize: min(size.height * 0.42, 52), weight: quiet ? .semibold : .bold)
                let words = NSAttributedString(string: text, attributes: [
                    .font: font,
                    .foregroundColor: light ? UIColor.white : quiet ? UIColor(Look.faint) : UIColor(Look.ink).withAlphaComponent(0.82),
                    .kern: quiet ? 5.0 : 0.0,
                ])
                let fits = words.size()
                words.draw(at: CGPoint(x: (size.width - fits.width) / 2, y: (size.height - fits.height) / 2))
            }
        }
    }
}
