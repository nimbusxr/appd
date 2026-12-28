// Returns: something bought comes back. The returns team's component, in a store. They write Go.
//
// It takes back what an order holds, wherever the order was placed: at this store's POS or
// online. The money goes back the way it came (payments refunds the order's payment), the item
// goes back on this store's shelf, and the order remembers. It refunds what was paid for the item,
// which is less than its price when the order had a discount, and never takes back more of a line
// than was bought.
//
// With no connection at all it still can, for a customer who is there. Their own phone shows who
// they are, the order, and that they agree to this return (`presented: "offline"` in the manifest:
// the host runs the route away from the origin for nobody else). The item is taken back then; the
// refund is owed, because only the origin can make one, and is made when the request is run again
// there, against the order as the origin has it. Until then nobody can know whether the same thing
// was taken back at another counter, so what is owed is capped.
package main

import (
	"encoding/json"
	"fmt"

	appd "github.com/nimbusxr/appd/sdk/go"
)

func init() { appd.Handle(handle) }
func main() {}

// settings is this component's configuration.
type settings struct {
	// The most one return may owe, in cents, while the store is cut off.
	OfflineLimit *int64 `json:"offlineLimit"`
}

// order is what this component reads of one; the rest is the orders team's.
type order struct {
	ID       string `json:"id"`
	Customer struct {
		ID *string `json:"id"`
	} `json:"customer"`
	Lines  []line `json:"lines"`
	Totals struct {
		Items *int64 `json:"items"`
	} `json:"totals"`
	Payment struct {
		ID json.RawMessage `json:"id"`
	} `json:"payment"`
	History []struct {
		Event event `json:"event"`
	} `json:"history"`
}

type line struct {
	SKU       string `json:"sku"`
	Name      string `json:"name"`
	Quantity  int64  `json:"quantity"`
	UnitPrice int64  `json:"unitPrice"`
	Amount    int64  `json:"amount"`
	whole     json.RawMessage
}

// A line is handed on as the orders team wrote it, with whatever else they put in it.
func (l *line) UnmarshalJSON(b []byte) error {
	type plain line
	l.whole = append(json.RawMessage(nil), b...)
	return json.Unmarshal(b, (*plain)(l))
}
func (l line) MarshalJSON() ([]byte, error) { return l.whole, nil }

// event is what an order remembers of a return.
type event struct {
	Type     string `json:"type"`
	SKU      string `json:"sku"`
	Name     string `json:"name"`
	Quantity int64  `json:"quantity"`
	Refunded int64  `json:"refunded"`
	At       string `json:"at"`
	By       any    `json:"by"`
	Owed     bool   `json:"owed,omitempty"`
	Consent  string `json:"consent,omitempty"`
}

// quote is what taking some of an order's line back comes to: the line, how many are left to
// return, and what was paid for this many.
type quote struct {
	Line   line  `json:"line"`
	Bought int64 `json:"bought"`
	Left   int64 `json:"left"`
	Amount int64 `json:"amount"`
}

func (o order) quote(sku string, quantity int64) (*quote, error) {
	var found *line
	var listed, returned int64
	for i := range o.Lines {
		listed += o.Lines[i].Amount
		if found == nil && o.Lines[i].SKU == sku {
			found = &o.Lines[i]
		}
	}
	if found == nil {
		return nil, appd.Refuse(409, "order %s has no %q", o.ID, sku)
	}
	for _, past := range o.History {
		if past.Event.Type == "return" && past.Event.SKU == sku {
			returned += past.Event.Quantity
		}
	}
	// A discount or tax makes what was paid other than the price.
	paid := listed
	if o.Totals.Items != nil {
		paid = *o.Totals.Items
	}
	var amount int64
	if listed > 0 {
		amount = (found.UnitPrice*quantity*paid + listed/2) / listed
	}
	return &quote{Line: *found, Bought: found.Quantity, Left: found.Quantity - returned, Amount: amount}, nil
}

func handle(r *appd.Request) (any, error) {
	switch {
	case r.Target() == "Returns" && r.Method == "quote":
		o, err := appd.Call[order]("orders", "get", appd.Arg[string](r, 0))
		if err != nil {
			return nil, err
		}
		return o.quote(appd.Arg[string](r, 1), max(appd.Arg[int64](r, 2), 1))
	case r.Target() == "Return":
		return takeBack(r)
	}
	return appd.Unknown(r)
}

func takeBack(r *appd.Request) (any, error) {
	var asked struct {
		OrderID  string `json:"orderId"`
		SKU      string `json:"sku"`
		Quantity int64  `json:"quantity"`
	}
	if err := r.HTTP().Read(&asked); err != nil {
		return nil, err
	}
	quantity := max(asked.Quantity, 1)
	o, err := appd.Call[order]("orders", "get", asked.OrderID)
	if err != nil {
		return nil, err
	}
	// Someone showed who they are: it has to be their own order.
	shown := appd.WhoPresented()
	if shown != nil && (o.Customer.ID == nil || *o.Customer.ID != shown.Subject) {
		return nil, appd.Refuse(403, "order %s is not this customer's", asked.OrderID)
	}
	q, err := o.quote(asked.SKU, quantity)
	switch {
	case err != nil:
		return nil, err
	case quantity > q.Bought:
		return nil, appd.Refuse(409, "order %s has only %d of %q", asked.OrderID, q.Bought, asked.SKU)
	case quantity > q.Left:
		return nil, appd.Refuse(409, "order %s has %d of %q left to return", asked.OrderID, q.Left, asked.SKU)
	}

	back := event{Type: "return", SKU: asked.SKU, Name: q.Line.Name, Quantity: quantity, Refunded: q.Amount, At: appd.Scope()}
	payment, err := appd.Call[any]("payments", "refund", o.Payment.ID, q.Amount)
	if appd.Offline(err) {
		most := int64(20_000)
		if limit := appd.Config[settings]().OfflineLimit; limit != nil {
			most = *limit
		}
		if q.Amount > most {
			return nil, appd.Refuse(409, "a return of %s has to wait until the store is online: without it, the most is %s", money(q.Amount), money(most))
		}
		payment, back.Owed = map[string]any{"id": o.Payment.ID, "owed": q.Amount}, true
	} else if err != nil {
		return nil, err
	}
	stock, err := appd.Call[any]("store.inventory", "restock", asked.SKU, quantity)
	if err != nil {
		return nil, err
	}
	if who := appd.Subject(); who != "" {
		back.By = who
	}
	if shown != nil {
		back.Consent = shown.ID
	}
	if _, err := appd.Call[any]("orders", "annotate", asked.OrderID, back); err != nil {
		return nil, err
	}
	if err := appd.Count("taken-back", uint32(quantity)); err != nil {
		return nil, err
	}
	when := "is on its way back to you"
	if back.Owed {
		when = "goes back the way you paid as soon as the store is online"
	}
	return appd.Created(map[string]any{
		"orderId": asked.OrderID, "sku": asked.SKU, "name": q.Line.Name, "quantity": quantity, "refunded": q.Amount, "owed": back.Owed, "payment": payment, "stock": stock,
		"says": fmt.Sprintf("%d × %s taken back. %s %s.", quantity, q.Line.Name, money(q.Amount), when),
	})
}

// money is an amount in cents as a person reads it: 1875 is "$18.75".
func money(cents int64) string {
	sign := ""
	if cents < 0 {
		sign, cents = "-", -cents
	}
	return fmt.Sprintf("%s$%d.%02d", sign, cents/100, cents%100)
}
