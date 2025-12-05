"""
Inference API - Python SDK for Decentralized GPU Compute Cluster
"""

__version__ = "0.1.0"

from .client import ModelAPI
from .exceptions import (
    InferenceAPIError,
    JobTimeoutError,
    PaymentError,
    ProviderError,
)

__all__ = [
    "ModelAPI",
    "InferenceAPIError",
    "JobTimeoutError",
    "PaymentError",
    "ProviderError",
]

