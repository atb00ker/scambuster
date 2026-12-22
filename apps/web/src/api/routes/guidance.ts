import {
  bankSchema,
  demonstrationSchema,
  detailsResponseSchema,
  guidanceSchema,
  listResponseSchema,
} from "@scambuster/contracts";
import { useQuery } from "@tanstack/react-query";
import { apiFetch } from "@web/api/client";
import API from "@web/api/endpoints";

const banksResponse = listResponseSchema(bankSchema);
const guidanceResponse = detailsResponseSchema(guidanceSchema);
const demonstrationsResponse = listResponseSchema(demonstrationSchema);

export function useBanks() {
  return useQuery({
    queryKey: ["banks"],
    queryFn: async () => (await apiFetch(API.banks, banksResponse)).items,
  });
}

export function useGuidance() {
  return useQuery({
    queryKey: ["guidance"],
    queryFn: async () => (await apiFetch(API.guidance, guidanceResponse)).data,
  });
}

export function useDemonstrations() {
  return useQuery({
    queryKey: ["demonstrations"],
    queryFn: async () => (await apiFetch(API.demonstrations, demonstrationsResponse)).items,
  });
}
