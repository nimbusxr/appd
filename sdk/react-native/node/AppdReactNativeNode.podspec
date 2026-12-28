# For an app that has React Native from CocoaPods. (One that has it from Swift packages is found by this file, and built by Package.swift.)
Pod::Spec.new do |s|
  s.name = "AppdReactNativeNode"
  s.version = "1.0.0"
  s.summary = "appd's edge host, for an app that goes on with no connection"
  s.source = { :path => "." }
  s.platforms = { :ios => "17.0" }
  s.source_files = "ios/*.{h,mm}"
  s.vendored_libraries = "ios/native/libappd_edge.a"
  s.frameworks = "Security", "SystemConfiguration"
  install_modules_dependencies(s)
end
