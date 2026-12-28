Pod::Spec.new do |s|
  s.name = 'appd_node'
  s.version = '0.1.0'
  s.summary = "appd's edge host, for an app that goes on with no connection."
  s.homepage = 'https://appd.invalid'
  s.author = 'appd'
  s.license = { :type => 'none', :text => '' }
  s.source = { :path => '.' }
  s.source_files = 'Classes/**/*'
  # Built by ../build.sh, for the simulator on a Mac with this one's processor.
  s.vendored_libraries = 'native/libappd_edge.a'
  s.pod_target_xcconfig = { 'EXCLUDED_ARCHS[sdk=iphonesimulator*]' => RUBY_PLATFORM.start_with?('arm64') ? 'x86_64' : 'arm64' }
  s.frameworks = 'Security', 'SystemConfiguration'
  s.dependency 'Flutter'
  s.platform = :ios, '17.0'
  s.swift_version = '5.0'
end
