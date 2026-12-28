Pod::Spec.new do |s|
  s.name = 'appd_phone'
  s.version = File.read(File.join(__dir__, '../pubspec.yaml'))[/^version: (\S+)/, 1]
  s.summary = 'What an appd app in Flutter asks of an iPhone.'
  s.homepage = 'https://appd.nimbusxr.us'
  s.author = 'appd'
  s.license = 'Apache-2.0'
  s.source = { :path => '.' }
  s.source_files = 'Classes/**/*'
  s.dependency 'Flutter'
  s.platform = :ios, '17.0'
  s.swift_version = '5.0'
end
