Pod::Spec.new do |s|
  s.name = 'appd_node'
  s.version = File.read(File.join(__dir__, '../pubspec.yaml'))[/^version: (\S+)/, 1]
  s.summary = "appd's edge host, for an app that goes on with no connection."
  s.homepage = 'https://appd.nimbusxr.us'
  s.author = 'appd'
  s.license = 'Apache-2.0'
  s.source = { :path => '.' }
  s.source_files = 'Classes/**/*'
  # A package from pub.dev has the library for iPhones and simulators; ../build.sh makes one for the simulator on a Mac with this one's processor.
  if File.exist?(File.join(__dir__, 'native/AppdEdge.xcframework')) then s.vendored_frameworks = 'native/AppdEdge.xcframework'
  else s.vendored_libraries = 'native/libappd_edge.a' end
  s.pod_target_xcconfig = { 'EXCLUDED_ARCHS[sdk=iphonesimulator*]' => RUBY_PLATFORM.start_with?('arm64') ? 'x86_64' : 'arm64' }
  s.frameworks = 'Security', 'SystemConfiguration'
  s.dependency 'Flutter'
  s.platform = :ios, '17.0'
  s.swift_version = '5.0'
end
