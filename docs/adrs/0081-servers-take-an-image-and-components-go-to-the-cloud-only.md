# ADR 81: Servers take one container image, and an application is released to the cloud only

Status: accepted; a server with its own disk is superseded by 111

**In the context of** an application on servers in the cloud and at the edge, which some operators run
with Kubernetes and others do not,
**facing** that teams release often and should not have to think of servers, and that the engine under
them changes seldom and should not change by accident,
**we decided for** two things that are shipped apart. The operator puts one container image on every
server: workerd and our host. Teams release components to the cloud, and each edge server and device
fetches what it may hold,
**and neglected** a container for each component (it would be the operator's to run, and could not be
replaced while the application runs), an image for the edge of its own, and a tool of ours that looks
after servers,
**to achieve** that whatever can run a container can run appd, and that a release never touches an image,
**accepting** that a server without a container runtime is not supported, that old and new hosts have to
get along while servers are updated one at a time, and that the operator has to have a way to do that,
**because** the two change at different speeds, for different reasons, at different people's hands.

## Detail

- **Containers and WebAssembly** do different jobs. The container keeps appd away from the machine.
  WebAssembly keeps components away from each other. Nothing that runs containers ever sees a component.
- **One image**, `appd` (`framework/server/Dockerfile`, `node framework/cli/image.mjs`). `APPD_SERVES=cloud`, or `edge`. Both
  have a `BUCKET` (at the edge since ADR 111, also where there is one server).
- `docs/deploying.md` says what a platform has to provide, and nothing in it is Kubernetes' alone.
- **The store at the edge** has to be S3-compatible and meet what workerd asks of a bucket. RustFS was
  tried, and lost nothing (`docs/deploying.md`). Garage says it cannot do conditional writes
  [by design](https://github.com/deuxfleurs-org/garage/blob/main-v2/doc/book/reference-manual/known-issues.md).
  SeaweedFS can, but had
  [two writers both win](https://github.com/seaweedfs/seaweedfs/issues/12842) while its servers disagreed
  about who is there. MinIO's repository is archived.
