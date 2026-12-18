//! Collection of all macros related to testing
//!
//! These macros help with generating tests to make sure that the API is as covered as can be.

/// Basic testing macro.
///
/// `$func_name` is the function to test. Due to limitations, the function will need to be repeated in `$func` callback.
/// `$id` is an optional field but used in place of the randomiser.
/// `$attr` is an additional optional field, used for things like `ignore = "..."`
#[macro_export]
macro_rules! TestBuilder {
    ($func_name:ident, $func:expr) => {
        $crate::TestBuilder!(@impl $func_name, $func, [l], []);
    };
    ($func_name:ident, $func:expr, $attr:meta) => {
        $crate::TestBuilder!(@impl $func_name, $func, [l], [$attr]);
    };
    ($func_name:ident, $func:expr, $id:expr) => {
        $crate::TestBuilder!(@impl $func_name, $func, [$id], []);
    };
    ($func_name:ident, $func:expr, $id:expr, $attr:meta) => {
        $crate::TestBuilder!(@impl $func_name, $func, [$id], [$attr]);
    };

    (@impl $func_name:ident, $func:expr, [l], [$($attr:meta)*]) => {
        #[tokio::test]
        $(#[$attr])*
        async fn $func_name() {
            let client = build_client();
            for _ in 0..5 {
                let random = rand::random_range(1_u32..100_000_u32);
                println!("ID: {random}");
                let res = $func(&client, &random).await;
                if $crate::error(&res).await {
                	println!("Hit error {:?}", res.err());
                	continue;
                } else {
                	res.expect("Test failed somehow...");
                 	break;
                }
            }
        }
    };
    (@impl $func_name:ident, $func:expr, [$id:expr], [$($attr:meta)*]) => {
        #[tokio::test]
        $(#[$attr])*
        async fn $func_name() {
            let client = build_client();
            $func(&client, $id).await.expect("Failed to call API");
        }
    };
}

/// Macro for making tests specified to testing the paginator endpoints.
///
/// These tests can take many minutes to run as although we're doing 100 entries per page, we are still limited.
#[macro_export]
macro_rules! TestPaginator {
    ($func_name: ident, $func:expr) => {
        pastey::paste! {
            #[tokio::test]
            #[ignore = "Paginator test, can take many minutes."]
            async fn [<$func_name _paginator>]() {
                let client = build_client();
                let mut page = 1_u32;
                for _ in 0..15 {
                    println!("Page: {page}");
                    let res = $func(&client, page).await;
                    let res = {
                        if $crate::error(&res).await {
                            res.unwrap()
                        } else {
                            res.expect("This should not fail")
                        }
                    };
                    if page == 1 {
                        page = rand::random_range(1..res.pagination.last_visible_page);
                        println!("Chosen page: {page}");
                    }
                    page += 1;
                    if !res.pagination.has_next_page {
                           break;
                    }
                }
            }
        }
    };
}

/// Create a test that runs many query arguments.
///
/// This tests that:
/// - The query arguments are valid (hopefully)
/// - The query arguments actually seem to do something.
///
/// # Usage
/// ```
/// use tenrai::{
///     TenraiAPI,
///     query::{
///         GenreQueryBuilder,
///         GenreQuery
///     }
/// };
/// TestQuery!(manga_genres, GenreQuery,
///     (async |client: &TenraiAPI, query: GenreQuery| client.genres_manga(query).await),
///     (|res: TenraiResponse<Vec<BasicInfo>>| res.data.len()),
///     {
///         filter:(|builder: &mut GenreQueryBuilder,_| {builder.filter(GenreFilter::Demographics);}),
///     }
/// );
///
/// # What not to test
/// - Page/limit parameters. Leave them to [TestPaginator]
/// - Parameters that don't remove data. (e.g. `sort`/`order_by`/`nulls`).
/// ```
#[macro_export]
macro_rules! TestQuery {
    (
    	$func_name: ident, $query: ident,
    	$func: expr,
     	$count: expr,
      	{
       		$(
         		$name:ident:$query_builder: expr,
         	)+
       	}
    ) => {
        pastey::paste! {
           #[tokio::test]
            async fn [<test_ $func_name _query>]() {
            	env_logger::init();
                let client = build_client();
                let mut rng = rand::rng();
                let base_data = $count(
                	$func(&client, $query::default())
                    .await
                    .expect("This should not fail")
                );
                $(
                	let mut builder = $query::builder();
                 	$query_builder(&mut builder, &mut rng);
                	let $name = $count(
                 		$func(&client, builder.build().unwrap())
                   		.await
                     	.expect("This should not fail")
                	);
                 	assert_ne!(base_data, $name, concat!("Panic in ", stringify!($name)));
                )+
            }
        }
    };
}

/// Another macro dedicated to making tests...
///
/// As much as the macro still requires dummy values for testing, it is only to build the builder.
/// As long as the values are valid, anything goes.
///
/// # Tests
/// When testing functions built with this macro, please use the provided test script found at [endpoints.sh](tests/endpoints.sh).
/// Testing via cargo works but is not recommended due to the startup/cleanup required.
///
/// # Usage
/// ```ignore
/// ParamTest!(anime, AnimeQueryBuilder, {
///     |builder: &mut AnimeQueryBuilder| {builder.query("e");},
///     |builder: &mut AnimeQueryBuilder| {builder.letter('e');},
///     // ...
/// });
/// ```
/// Note that, they can be stacked
/// ```
/// |builder: &mut AnimeQueryBuilder| {builder.nulls(Nulls::First).order_by(OrderBy::Rank);},
/// ```
/// and both will be parsed at the same time.
#[macro_export]
macro_rules! ParamTest {
    ($endpoint:ident, $builder:ident, {
    	$(
     		$param:expr,
     	)+
    }) => {
        pastey::paste! {
            #[test]
            #[ignore = "Please run via the script tests/endpoints.sh"]
            pub fn [<test_param_ $endpoint>]() {
            	let mut params = get_endpoints_params_file(&stringify!($endpoint).replace("_", "-"));
          		$(
            		{
	              		let mut builder = $builder::default();
	              		$param(&mut builder);
	                	let param_details = builder
	                 		.build()
	                   		.expect("Builder should never fail. API changed without updating tests")
	                     	.to_string();
						// println!("{param_details}");
						let parsed = param_details
							.strip_prefix("?")
							.expect("Prefix should always exist")
							.split("&")
							.map(|v| v
								.split_once("=")
								.expect("Value and key pair should always exist").0
								.to_owned()
							)
							.collect::<Vec<String>>();
						for param in parsed {
	                    	let pos = params.iter().position(|v| *v == param);
		                    params.remove(pos.unwrap_or_else(|| panic!("Invalid Query: {param}")));
						}
              		}
               	)+

                if params.len() > 0 {
                	println!("Not Dealt with: {params:?}");
                }
                assert_eq!(params.len(), 0);
            }
        }
    };
}
