import { detailsResponseSchema, guidanceSchema } from "@scambuster/contracts";
import { useQuery } from "@tanstack/react-query";
import { apiFetch } from "@web/api/client";
import API from "@web/api/endpoints";

const guidanceResponse = detailsResponseSchema(guidanceSchema);

export function useGuidance() {
  return useQuery({
    queryKey: ["guidance"],
    queryFn: async () => (await apiFetch(API.guidance, guidanceResponse)).data,
  });
}
