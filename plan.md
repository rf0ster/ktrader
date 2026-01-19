We are going to be building a proxy api from our app to the Kalshi API. 
Take a look at the src/api/proxy/ folder to see how we are architecting this. 

We will add a new file for each resource we want to proxy. For example:
 - For the 'markets' resource, there will be a folder called markets at src/kalshi/resources/markets.
 - We will create a corresponding proxy resource at src/api/resources/proxy/markets.rs
 - Every API method in the original src/kalshi/resources/markets/ folder should have an exact duplicate API in the proxy file for that resource.
 - There should be a one-to-one mapping between the API methods in the original resource and the proxy resource.
 - There should be no new structs or types created in the proxy resource, as there should be a one-to-one mapping between the API methods in the original resource and the proxy resource.

For help on each resource, there is an openapi.yml file that gives a description for each API method.

Add the following resources to the proxy API: live_data, market, milestones, portfolio, search, and series

