# A small Kubernetes

The ordinary `kubectl` talks to an application on appd, and real containers start on this computer. It is here to show that
appd can carry a control plane: something that is told what somebody wants, compares it with what there is, and goes on until
the two agree, whatever dies meanwhile.

It is not a Kubernetes to run anything on. It knows deployments, replica sets, pods, services, nodes, events and logs, and
nothing else; nobody signs in; and its two machines are two programs on one computer. What is left out is
[listed below](#what-it-does-not-do).

```sh
mise run kubernetes
```

That is all of it: it starts appd, two machines and three pods, and says what to try. It needs Docker and `kubectl`. Once
everything is built it takes some seconds, the first time some minutes. Ctrl-C ends it and takes everything away.

## What there is to see

The page at <http://localhost:8080> asks a service again and again, and shows which pod answered, with which version. Beside it, in
another terminal:

```sh
export KUBECONFIG=$PWD/.data/kubernetes-8777/kubeconfig APPD_URL=http://127.0.0.1:8777
kubectl get pods -o wide -w
```

Where one of these ports is taken, the next that is free is used: the command prints the address of the page, and this line, as they are.
The file is this example's own, and nothing here reads or writes `~/.kube/config`.

In a third terminal, after the same first line:

| Type | What happens |
|---|---|
| `docker kill $(docker ps -qf name=$(kubectl get pods -o name \| head -1 \| cut -d/ -f2))` | A container dies. It is back within two seconds, and `kubectl get pods` counts it as restarted. What is asked of it within the first second gets no answer, as in any Kubernetes: only then does everybody know that it is gone |
| `kubectl scale deployment/hello --replicas=6` | Three more start, on the machine that has fewer |
| `kubectl set image deployment/hello hello=hello:2` | A new version, pod by pod. Here no question is lost: a new pod is asked once it is ready, and an old one goes on for a second after it was told to end |
| `kubectl rollout undo deployment/hello` | And back |
| `kubectl describe deployment hello` | What was done, step by step |
| `kubectl logs deployment/hello -f` | What a pod writes, as it writes it |
| `kubectl delete -f examples/kubernetes/hello/hello.yaml` | All of it goes, and `kubectl apply -f` brings it back |

### What a Kubernetes does not show so easily

**The control plane dies in the middle of an update.** This begins one, and a second later kills the instance of appd that runs
it:

```sh
kubectl set image deployment/hello hello=hello:2; sleep 1; kill -9 $(lsof -ti tcp:8777 -sTCP:LISTEN)
kubectl rollout status deployment/hello
```

It is started again, and the update goes on where it was. The page is answered all the time, because what runs does not need
the control plane.

**A machine is cut off.** In the terminal of `mise run kubernetes`, press `1`: that cuts the line of `machine-1`. Its pods go on,
and one that dies is started again there. After 40 seconds `kubectl get nodes` says `NotReady`, and what is sent to
the service goes to the other machine's pods. Press `1` again: the line is back, and the machine says what happened
meanwhile, with the times at which it did.

**A whole building is cut off, and its control plane goes on.** Started like this, the machines and `kubectl` are in a building
that has a server of its own, and that server's line leads to appd:

```sh
mise run kubernetes -- --building
```

Press `0`: the building's line is cut. Do any of the above: more pods start, one that is killed comes back, a new version is rolled
out. The building's server runs the same components on its own copy of the cluster. Meanwhile appd itself still has the pods it
knew of (`kubectl --kubeconfig .data/kubernetes-8777/kubeconfig-cloud get pods`). Press `0` again: within some seconds it has the
same pods as the building, with the same names, and no container was started again for it. How long the line was cut makes no difference: the
pods say that they stay with their machines (`tolerations`), however long appd does not hear of these.

**One part of the control plane is replaced while it works.** Version 3 of the page does not start, so an update to it gets
nowhere. Kubernetes leaves it at that, and somebody has to go back. Here, what looks after deployments is one component, and a
newer version of it takes back what gets nowhere. The first two lines are the update, the third replaces the component while the
update stands still:

```sh
kubectl patch deployment hello -p '{"spec":{"progressDeadlineSeconds":20}}'
kubectl set image deployment/hello hello=hello:3
framework/cli/appd replace kubernetes cluster deployments 1.1.0
kubectl get replicasets -w
```

After twenty seconds the pods of version 3 are gone, and `kubectl describe deployment hello` says why. The component itself is
taken back the same way, with `1.0.0`. Nothing else is started again for it, and nobody who asks something meanwhile is turned
away.

## How it is made

| Here | What it does | In a Kubernetes |
|---|---|---|
| `components/api` | Answers what `kubectl` asks, decides every change, and tells the others what changed | `kube-apiserver` and etcd |
| `components/deployments` | Turns a deployment into replica sets, one for each version of its pods, and moves pods from the old to the new | One of the many parts of `kube-controller-manager`, which is released as a whole |
| `components/replicasets` | Has as many pods as each replica set says | " |
| `components/nodes` | Notices that a machine is not heard from any more | " |
| `components/endpoints` | Knows which pods are behind a service, and which of them can answer | " |
| `components/garbage` | Removes what belonged to something that is gone | " |
| `components/scheduler` | Chooses the machine for each pod | `kube-scheduler` |
| `machine/` | Starts and ends the containers of one machine, asks them how they are, and forwards what is sent to a service | kubelet and `kube-proxy` |
| `components/hollow-machine` | Only says that it runs its pods, and starts no container. The tests use it, and it is for trying the cluster where there is no Docker | The hollow nodes of kubemark, and KWOK |

`pieces/` is what the components share, `compositions/cluster.yaml` makes one application of them (without `hollow-machine`), and `hello/` is the page.

`machine/` is no component but a small program on each machine, which talks to the cluster as a kubelet does, over Kubernetes'
own API. Whoever may talk to Docker owns the machine it runs on, and a component can reach nothing of the machine it runs on:
that is what makes it safe to run one.

What appd does for the others is most of what makes a control plane hard to write:

- **Nothing that is to be done gets lost.** A controller is told of a change, and notes in a record of its own which object that
  concerns. appd runs the controller because that record changed (`"after": "Reconcile"` in its manifest): one run at a time
  for each object, again until it succeeds, and elsewhere if the machine it ran on died. In a Kubernetes this is a queue in
  the controller's memory.
- **A controller that comes knows of everything.** Whichever is installed, or replaced by another version, is told of all there is as
  soon as a machine says again that it is there, which each does every ten seconds. It does not have to wait for a change.
- **What does not happen is noticed too.** A machine that says nothing is no change. So the run that looks after it asks
  to be run again at the time by which the machine should have been heard (`again`).
- **`kubectl get -w` is one question whose answer goes on.** `api` answers what changed since it was last asked, and appd asks it again
  when something did.
- **Each controller is a component** that knows the others only by what they put into the cluster. It is released, tried
  and taken back by itself.

All resources of one kind are one record, which decides their changes in one order: that is what the version of a resource
is. So this is made for hundreds of pods, not for ten thousand. A building that is cut off counts by itself, and so does
everybody else. So a version says not only how many changes there were but also which, by some digits at its end. Whoever comes with
one from another history is told that it has expired, and asks for everything again, as any client of a Kubernetes does.

## With no connection

| What is gone | What goes on | What waits |
|---|---|---|
| The control plane | Every container, and the services. A machine starts again what ends, and goes by what it heard last, also when it is started again itself | Anything new: `kubectl`, updates, and pods that would have to go to another machine |
| The line of one machine | The same, on that machine | It is `NotReady` after 40 seconds and gets no new pods. After five more minutes, or as many seconds as a pod's `tolerations` say, its pods are started elsewhere, and it ends its own once it hears of that |
| The line of a building with a server of its own | Everything in the building: `kubectl`, updates, new pods, and a machine that dies there | What appd shows to who asks it from elsewhere. When the line is back it hears of all of it, one after another, and does the same. Were something in the building changed from both sides meanwhile, what reaches appd last counts, as with any two people who change the same |

## What it does not do

- **Who may do what.** Everybody who reaches the address may do everything. It listens on this computer only.
- **Other kinds of resources**: ConfigMaps, Secrets, StatefulSets, DaemonSets, Jobs, volumes, Ingresses, roles, and kinds that
  people add.
- **In a pod**: volumes, init containers, `exec`, `port-forward`, `preStop`, variables from a ConfigMap. Images are not pulled:
  they have to be on this computer.
- **Names and addresses inside the cluster.** A service is reached from this computer, at its `nodePort` or, as a
  `LoadBalancer`, at its own port. Its `CLUSTER-IP` is a number that leads nowhere, and there is no DNS.
- **`kubectl create deployment` and `create namespace`**, which send something else than JSON. `kubectl apply -f` and
  `create -f` do the same.
- **`kubectl apply --server-side`, `explain`, `top`** and `auth can-i`.

The rules it does have are Kubernetes' own, down to the words in `kubectl describe`: how many pods more and fewer there may
be during an update, which pod goes first when there are too many, when a machine counts as lost, how a patch is merged. They
were taken from its [documentation](https://kubernetes.io/docs/concepts/workloads/controllers/deployment/) and its source
([`pkg/controller`](https://github.com/kubernetes/kubernetes/tree/master/pkg/controller)), and written anew.
