# For an app that has React Native from CocoaPods. (One that has it from Swift packages is found by this file, and built by Package.swift.)
Pod::Spec.new do |s|
  s.name = "AppdReactNativeMap"
  s.version = "1.0.0"
  s.summary = "Apple's map with blocks on it, for an app that shows an appd application"
  s.source = { :path => "." }
  s.platforms = { :ios => "17.0" }
  s.source_files = "ios/**/*.{h,mm,swift}"
  s.swift_version = "5.0"
  install_modules_dependencies(s)
end
