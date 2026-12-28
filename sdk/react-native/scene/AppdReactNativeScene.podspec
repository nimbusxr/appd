require "json"
# For an app that has React Native from CocoaPods. (One that has it from Swift packages is found by this file, and built by Package.swift.)
Pod::Spec.new do |s|
  s.name = "AppdReactNativeScene"
  s.version = JSON.parse(File.read(File.join(__dir__, "package.json")))["version"]
  s.summary = "Things in three dimensions that somebody turns and presses, for an app that shows an appd application"
  s.homepage = "https://appd.nimbusxr.us"
  s.license = "Apache-2.0"
  s.author = "NimbusXR"
  s.source = { :path => "." }
  s.platforms = { :ios => "17.0" }
  s.source_files = "ios/**/*.{h,mm,swift}"
  s.swift_version = "5.0"
  install_modules_dependencies(s)
end
