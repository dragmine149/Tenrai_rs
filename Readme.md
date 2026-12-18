# Tenrai API
A rust wrapper for the [Tenrai API](https://tenrai.org/)

# Versioning / Updates
- Major -> Same as Tenrai API version
- Minor / Patch -> Whatever i fell like.

The major version will be supported for as long as it's online. Minor versions are going to be dropped way quicker.

See [Changelog](./changelog.md) for how the two versions link.

## Version 1.3
The next major crate version will be `1.3`, which can be currently tested by using the main branch.

`v1.3` aims for the following:
- Bringing the crate upto date with the latest API version (from `v1.0.25`)
- Complete documentation (and better documentation)

After `v1.3`, updates are unlikely to happen until the API updates (wherever that be a `.z` update or v2)

# Feature Flags
<details>
  <summary>auto_retry (default)</summary>

Automatically retry upon certain errors. This will delay the response but make it more likely an OK response is returned.

Currently, the following status codes are auto-retried:
- 429 (rate-limited)

</details>
<details>
  <summary>Categorisation (default)</summary>

Splits up all query parameters into categories. *with some exceptions*
For example, this turns something like:
```rs
// For example, this turns
AnimeQuery::builder()
	.page(200_u32)
	.limit(30_u32)
	.query("some query")
	.sfw(true)
	.build();
// into
AnimeQuery::builder()
	.page(|page| page.page(200_u32).limit(30_u32))
	.search(|search| search.query("some query"))
	.sfw(|sfw| sfw.sfw(true))
	.build();
// or
AnimeQuery::builder()
	.page()
		.page(200_u32)
		.limit(30_u32)
		.finish()
	.search()
		.query("some query")
		.finish()
	.sfw()
		.sfw(true)
		.finish()
	.build()
```
There will never be any sub-categories. And all categorise will have aliases assigned to them in order to find sub-parameters easier.
Categorise will follow those shown on official docs first, and splitting up where necessary. 

This does not change how the request is made. Just how the code is written.

## Exceptions
In the following cases, they will not be categorised:
- When there is too little parameters
	- However, if a previous category exists, that will still be made.
- When the left other parameters don't go into any category.
	- Kinda just an "other"

</details>
<details>
  <summary>sfw / sfw_strict</summary>

By default, `sfw` and `sfw_strict` are not enabled for any request. Requiring the passing of the related parameter.
By enabling these features, this makes the related parameters enabled by default. 

When enabled, doing `.sfw(true)` will do nothing, however doing `.sfw(false)` is still possible.

Note that the related feature will always be passed, whereas without the feature it is only passed when specified. (API defaults to false)

</details>
<details>
  <summary>custom</summary>

The custom feature should rarely be required. It exposes a function allowing direct access to the request function without any verification checks.

The only checks performed are those when making the request itself.

</details>
<details>
  <summary>log</summary>

Use the [log crate](https://crates.io/crates/log) to print additional output. 

This is used in cases like auto-retry, to output more information that isn't directly returned by the function.
You probably won't get much use out of this other than debugging related.

</details>
<details>
  <summary>rate</summary>

Implements a local client-based rate limiter. Do note this can't take into account IP-based or Key-based limits.
Due to not being able to account for other clients, this is an opt-in feature.

The local limit applied depends on if a server key is provided or not.
- Without a server-key: One request every 500ms (2/s)
- With a server-key: One request every 200ms (5/s)

Wilst technically we can go up to 4/s w/o a server key. The limit is at 2/s to avoid hitting the 120/m limit.
Server keys don't have this restriction as they can do 300/min which is in-line with the 5/s limit.

NOTE: The rate feature does not guarantee that a limit will never be hit. Especially with multiple clients using the same IP/Server-key.
It is here to reduce the chance of this one client hitting the limit.

</details>
<details>
  <summary>strict</summary>

This is intended for development work. Applies `#[serde(deny_unknown_fields)]` to everything making sure nothing gets missed out.
If the API updates without this crate updating, there is a high likelihood of something breaking if this feature is enabled. 

</details>
<details>
  <summary>test</summary>

Like the `strict` feature. This is also intended for development work. Enables the following features:
- strict
- log
- rate

</details>


# Documentation
Everything has been documentated in line with the [official API documentation](https://api.tenrai.org/documentation)
However in some cases, documentation will be slightly reworded to make more sense or to explain more that the official one lacks.

See: <https://docs.rs/tenrai/latest/tenrai/struct.TenraiAPI.html> for the exact documentation.

## Naming
Most variable names are done in line with the official API documentation. But there are many cases where the name is different.

A common case is `type` due to being a keyword in rust. Other renames have been done for rust usability. At the very least the new names should match the official ones decently enough.

# Contributions
Contribtuions are welcome, however please open an issue first for anything that is not of the following list:
- Updating API Versions
- Fixing inconsistencies with the official documentation.
	- NOTE: Some documentation has been rewritten slightly. This is only meant for missing docs/different method docs on said method.
