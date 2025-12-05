"""
Custom exceptions for the Inference API
"""


class InferenceAPIError(Exception):
    """Base exception for Inference API errors"""
    pass


class JobTimeoutError(InferenceAPIError):
    """Raised when a job doesn't complete within the timeout"""
    pass


class PaymentError(InferenceAPIError):
    """Raised when there's an issue with payment/escrow"""
    pass


class ProviderError(InferenceAPIError):
    """Raised when there's an issue with provider execution"""
    pass


class ValidationError(InferenceAPIError):
    """Raised when input validation fails"""
    pass

