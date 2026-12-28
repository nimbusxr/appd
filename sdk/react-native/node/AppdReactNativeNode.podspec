require "json"
# For an app that has React Native from CocoaPods. (One that has it from Swift packages is found by this file, and built by Package.swift.)
Pod::Spec.new do |s|
  s.name = "AppdReactNativeNode"
  s.version = JSON.parse(File.read(File.join(__dir__, "package.json")))["version"]
  s.summary = "appd's edge host, for an app that goes on with no connection"
  s.homepage = "https://appd.nimbusxr.us"
  s.license = "Apache-2.0"
  s.author = "NimbusXR"
  s.source = { :path => "." }
  s.platforms = { :ios => "17.0" }
  s.source_files = "ios/*.{h,mm}"
  # A package from npm has the library for iPhones and simulators; build.sh makes one for the simulator of this Mac.
  if File.exist?(File.join(__dir__, "ios/native/AppdEdge.xcframework")) then s.vendored_frameworks = "ios/native/AppdEdge.xcframework"
  else s.vendored_libraries = "ios/native/libappd_edge.a" end
  s.frameworks = "Security", "SystemConfiguration"
  install_modules_dependencies(s)
end
