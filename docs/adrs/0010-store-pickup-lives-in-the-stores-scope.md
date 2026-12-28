# ADR 10: Store pickup lives in the store's scope

Status: accepted

**In the context of** where `store-pickup` is installed,
**facing** the specification's sketch, which lists it under `ecommerce`, and the per-store
rollout the specification describes elsewhere,
**we decided for** a `store-pickup` in the scope of each store that offers pickup, requiring
that store's own `store.fulfillment` and importing checkout, orders, reservations and
notifications from the online scope
**and neglected** one `store-pickup` under `ecommerce` for all stores,
**to achieve** pickup at a store that exists exactly when that store's composition has what it
takes,
**accepting** an instance for each store, and four imports across scopes,
**because** that is the per-store rollout, expressed by the composition alone.

## Detail

The specification's sketch lists it under `ecommerce`. Here each store that offers pickup runs
its own `store-pickup`, which requires the store's own `store.fulfillment` and imports checkout,
orders, reservations and notifications from the online scope. Pickup at a store then exists
exactly when that store's composition has what it takes, which is the per-store rollout the
specification describes elsewhere.
