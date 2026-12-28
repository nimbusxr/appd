Pod::Spec.new do |s|
  s.name = 'appd_camera'
  s.version = '0.1.0'
  s.summary = 'What the camera of an iPhone sees and reads, for an appd app in Flutter.'
  s.homepage = 'https://appd.invalid'
  s.author = 'appd'
  s.license = { :type => 'none', :text => '' }
  s.source = { :path => '.' }
  s.source_files = 'Classes/**/*'
  s.dependency 'Flutter'
  s.platform = :ios, '17.0'
  s.swift_version = '5.0'
end
