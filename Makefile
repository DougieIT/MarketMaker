create:
	kind create cluster --config kubernetes/kind.yaml
	kind load docker-image market-maker --name market-maker
	kubectl apply -f kubernetes/manifests/exchange/

delete:
	kind delete cluster --name market-maker

recreate: delete create