# For an app that has React Native from CocoaPods. (One that has it from Swift packages is found by this file, and built by Package.swift.)
Pod::Spec.new do |s|
  s.name = "AppdReactNative"
  s.version = "1.0.0"
  s.summary = "What of the appd SDK for React Native is not JavaScript"
  s.source = { :path => "." }
  s.platforms = { :ios => "17.0" }
  s.source_files = "ios/*.{h,mm}"
  install_modules_dependencies(s)
end
