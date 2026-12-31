# The login for this place's store

`bucket` goes here, if you want to change the login while the servers run: a line `AWS_ACCESS_KEY_ID=…`, a line `AWS_SECRET_ACCESS_KEY=…`, and
`AWS_SESSION_TOKEN=…` if there is one. Without it the servers take `STORE_ID` and `STORE_SECRET`.
[How to change it](../../../../docs/deploying.md#the-login-for-the-bucket). Git ignores it, for it is a password.
